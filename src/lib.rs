#[cfg(any(target_arch = "wasm32", test))]
mod format;
pub mod lunar;
mod lunar_table;
pub mod solar_terms;

#[cfg(target_arch = "wasm32")]
mod wasm_abi {
    use std::ptr::null_mut;

    use crate::format;
    use crate::lunar;
    use crate::solar_terms::solar_term_code;

    #[repr(C)]
    pub struct Buffer {
        // BUFFERED_V1 reads only the first two fields. Keep the allocation
        // alive with its original capacity until the host destroys the handle.
        data: *mut u8,
        size: u32,
        _storage: Vec<u8>,
    }

    impl Buffer {
        fn wrap(mut storage: Vec<u8>, size: u32) -> *mut Self {
            debug_assert!(size as usize <= storage.capacity());
            Box::into_raw(Box::new(Self {
                data: storage.as_mut_ptr(),
                size,
                _storage: storage,
            }))
        }

        fn output(bytes: Vec<u8>) -> *mut Self {
            let size = bytes.len() as u32;
            Self::wrap(bytes, size)
        }
    }

    #[link(wasm_import_module = "env")]
    extern "C" {
        fn clickhouse_throw(ptr: *const u8, size: u32);
    }

    fn fail(message: &str) -> *mut Buffer {
        unsafe {
            clickhouse_throw(message.as_ptr(), message.len() as u32);
        }
        null_mut()
    }

    #[no_mangle]
    pub extern "C" fn clickhouse_create_buffer(size: u32) -> *mut Buffer {
        // The host writes the input into spare capacity before calling a UDF.
        let mut storage = Vec::new();
        if storage.try_reserve_exact(size.max(1) as usize).is_err() {
            return null_mut();
        }
        Buffer::wrap(storage, size)
    }

    #[no_mangle]
    pub extern "C" fn clickhouse_destroy_buffer(handle: *mut Buffer) {
        if !handle.is_null() {
            // The host returns each handle from Buffer::wrap exactly once.
            unsafe { drop(Box::from_raw(handle)) };
        }
    }

    unsafe fn input_bytes<'a>(handle: *mut Buffer) -> &'a [u8] {
        if handle.is_null() {
            return &[];
        }
        let buffer = &*handle;
        if buffer.size == 0 || buffer.data.is_null() {
            return &[];
        }
        std::slice::from_raw_parts(buffer.data, buffer.size as usize)
    }

    fn read_varint(bytes: &[u8], position: &mut usize) -> Result<usize, &'static str> {
        let mut value: u64 = 0;
        let mut shift = 0u32;
        loop {
            if *position >= bytes.len() {
                return Err("truncated RowBinary string length");
            }
            let byte = bytes[*position];
            *position += 1;
            value |= ((byte & 0x7f) as u64) << shift;
            if byte & 0x80 == 0 {
                break;
            }
            shift += 7;
            if shift >= 64 {
                return Err("RowBinary string length varint is too long");
            }
        }
        if value > bytes.len() as u64 {
            return Err("RowBinary string length exceeds input buffer");
        }
        Ok(value as usize)
    }

    fn write_varint(out: &mut Vec<u8>, mut value: usize) {
        while value >= 0x80 {
            out.push((value as u8) | 0x80);
            value >>= 7;
        }
        out.push(value as u8);
    }

    fn read_string<'a>(bytes: &'a [u8], position: &mut usize) -> Result<&'a [u8], &'static str> {
        let length = read_varint(bytes, position)?;
        if *position + length > bytes.len() {
            return Err("RowBinary string is truncated");
        }
        let value = &bytes[*position..*position + length];
        *position += length;
        Ok(value)
    }

    fn invalid_buffer_size() -> *mut Buffer {
        fail("invalid RowBinary input buffer size")
    }

    #[no_mangle]
    pub extern "C" fn to_lunar(input: *mut Buffer, num_rows: u32) -> *mut Buffer {
        let bytes = unsafe { input_bytes(input) };
        let rows = num_rows as usize;
        let expected = match rows.checked_mul(4) {
            Some(value) => value,
            None => return invalid_buffer_size(),
        };
        if bytes.len() != expected {
            return invalid_buffer_size();
        }

        let mut out = Vec::with_capacity(rows * 9);
        for chunk in bytes.chunks_exact(4) {
            let day = i32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]);
            match lunar::to_lunar(day) {
                Ok(lunar_date) => {
                    out.extend_from_slice(&lunar_date.year.to_le_bytes());
                    out.push(lunar_date.month);
                    out.push(lunar_date.day);
                    out.push(lunar_date.is_leap as u8);
                    out.push(solar_term_code(day));
                    out.push(lunar_date.is_lunar_uncertain as u8);
                    out.push(lunar_date.is_solar_term_uncertain as u8);
                    out.push(lunar_date.is_big_month as u8);
                }
                Err(message) => return fail(message),
            }
        }
        Buffer::output(out)
    }

    #[no_mangle]
    pub extern "C" fn from_lunar(input: *mut Buffer, num_rows: u32) -> *mut Buffer {
        let bytes = unsafe { input_bytes(input) };
        let rows = num_rows as usize;
        let expected = match rows.checked_mul(5) {
            Some(value) => value,
            None => return invalid_buffer_size(),
        };
        if bytes.len() != expected {
            return invalid_buffer_size();
        }

        let mut out = Vec::with_capacity(rows * 4);
        for chunk in bytes.chunks_exact(5) {
            let year = u16::from_le_bytes([chunk[0], chunk[1]]);
            let month = chunk[2];
            let day = chunk[3];
            let leap_byte = chunk[4];
            if leap_byte > 1 {
                return fail("is_leap_month must be 0 or 1");
            }
            match lunar::to_gregorian(year, month, day, leap_byte == 1) {
                Ok(day_number) => out.extend_from_slice(&day_number.to_le_bytes()),
                Err(message) => return fail(message),
            }
        }
        Buffer::output(out)
    }

    #[no_mangle]
    pub extern "C" fn format_lunar(input: *mut Buffer, num_rows: u32) -> *mut Buffer {
        let bytes = unsafe { input_bytes(input) };
        let rows = num_rows as usize;
        let mut position = 0usize;
        let mut out = Vec::with_capacity(rows * 32);
        let mut row_buffer = Vec::new();
        let mut parsed = format::ParsedFormat::default();

        for _ in 0..rows {
            // Minimum row size is 5 bytes: 4-byte Date32 + 1-byte string length varint.
            if bytes.len() - position < 5 {
                return invalid_buffer_size();
            }
            let day = i32::from_le_bytes([
                bytes[position],
                bytes[position + 1],
                bytes[position + 2],
                bytes[position + 3],
            ]);
            position += 4;

            let format_bytes = match read_string(bytes, &mut position) {
                Ok(value) => value,
                Err(message) => return fail(message),
            };

            parsed.update(format_bytes);
            row_buffer.clear();
            match lunar::to_lunar(day) {
                Ok(lunar_date) => {
                    parsed.render(lunar_date, day, &mut row_buffer);
                }
                Err(message) => {
                    if parsed.has_throw {
                        let (year, month, day_of_month) = lunar::civil_from_days(day);
                        let detail = format!(
                            "{year:04}-{month:02}-{day_of_month:02} (Date32 day {day}): {message}"
                        );
                        return fail(&detail);
                    }
                }
            }
            write_varint(&mut out, row_buffer.len());
            out.extend_from_slice(&row_buffer);
        }

        if position != bytes.len() {
            return fail("unexpected trailing bytes in RowBinary input buffer");
        }
        Buffer::output(out)
    }
}
