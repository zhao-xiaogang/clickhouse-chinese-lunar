-- Run after inserting the chinese_lunar.wasm module into system.webassembly_modules.
-- Requires:
--   <allow_experimental_webassembly_udf>true</allow_experimental_webassembly_udf>
--   <webassembly_udf_engine>wasmtime</webassembly_udf_engine>

CREATE OR REPLACE FUNCTION toChineseLunarDate
LANGUAGE WASM
ABI BUFFERED_V1
FROM 'chinese_lunar' :: 'to_lunar'
ARGUMENTS (date Date32)
RETURNS Tuple(year UInt16, month UInt8, day UInt8, is_leap_month Bool, solar_term UInt8, is_lunar_uncertain Bool, is_solar_term_uncertain Bool, is_big_month Bool)
DETERMINISTIC
SETTINGS serialization_format = 'RowBinary';

CREATE OR REPLACE FUNCTION fromChineseLunarDate
LANGUAGE WASM
ABI BUFFERED_V1
FROM 'chinese_lunar' :: 'from_lunar'
ARGUMENTS (year UInt16, month UInt8, day UInt8, is_leap_month Bool)
RETURNS Date32
DETERMINISTIC
SETTINGS serialization_format = 'RowBinary';

CREATE OR REPLACE FUNCTION formatChineseLunarDate
LANGUAGE WASM
ABI BUFFERED_V1
FROM 'chinese_lunar' :: 'format_lunar'
ARGUMENTS (
    date Date32,
    format String
)
RETURNS String
DETERMINISTIC
SETTINGS serialization_format = 'RowBinary';
