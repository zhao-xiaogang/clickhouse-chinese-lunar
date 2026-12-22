-- Run after inserting the WASM module named 'chinese_lunar' into system.webassembly_modules.
-- Requires:
--   <allow_experimental_webassembly_udf>true</allow_experimental_webassembly_udf>
--   <webassembly_udf_engine>wasmtime</webassembly_udf_engine>
--
-- webassembly_udf_enable_fuel = false disables ClickHouse's per-invocation WASM fuel limit.
-- By default ClickHouse passes whole blocks (webassembly_udf_max_input_block_size = 0) and each
-- row of string formatting consumes a few thousand instructions, which exceeds the default fuel
-- budget (~102.4M instructions) for blocks above roughly 16k rows. Query cancellation / timeouts
-- still work via wasmtime epoch interruption, and format parsing is single-pass and non-recursive.

CREATE OR REPLACE FUNCTION toChineseLunarDate
LANGUAGE WASM
ABI BUFFERED_V1
FROM 'chinese_lunar' :: 'to_lunar'
ARGUMENTS (date Date32)
RETURNS Tuple(year UInt16, month UInt8, day UInt8, is_leap_month Bool, solar_term UInt8, is_lunar_uncertain Bool, is_solar_term_uncertain Bool, is_big_month Bool)
DETERMINISTIC
SETTINGS serialization_format = 'RowBinary', webassembly_udf_enable_fuel = false;

CREATE OR REPLACE FUNCTION fromChineseLunarDate
LANGUAGE WASM
ABI BUFFERED_V1
FROM 'chinese_lunar' :: 'from_lunar'
ARGUMENTS (year UInt16, month UInt8, day UInt8, is_leap_month Bool)
RETURNS Date32
DETERMINISTIC
SETTINGS serialization_format = 'RowBinary', webassembly_udf_enable_fuel = false;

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
SETTINGS serialization_format = 'RowBinary', webassembly_udf_enable_fuel = false;
