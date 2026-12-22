#!/usr/bin/env node
// Tests the WebAssembly module against the ClickHouse BUFFERED_V1 RowBinary ABI
// without a running ClickHouse server.

const fs = require("fs");
const path = require("path");

const wasmPath = process.argv[2] || path.join(
  __dirname, "..", "target", "wasm32-unknown-unknown", "release", "chinese_lunar_wasm.wasm"
);

let instance = null;
let lastThrown = null;

const imports = {
  env: {
    clickhouse_throw(ptr, size) {
      const memory = new Uint8Array(instance.exports.memory.buffer);
      const message = Buffer.from(memory.slice(ptr, ptr + size)).toString("utf8");
      lastThrown = message;
      throw new Error("wasm throw: " + message);
    },
  },
};

const moduleBytes = fs.readFileSync(wasmPath);
const wasmModule = new WebAssembly.Module(moduleBytes);
instance = new WebAssembly.Instance(wasmModule, imports);

function view() {
  return new DataView(instance.exports.memory.buffer);
}

function bytes() {
  return new Uint8Array(instance.exports.memory.buffer);
}

function readBuffer(handle) {
  const dataView = view();
  const ptr = dataView.getUint32(handle, true);
  const size = dataView.getUint32(handle + 4, true);
  return Buffer.from(bytes().slice(ptr, ptr + size));
}

function writeInput(data) {
  const handle = instance.exports.clickhouse_create_buffer(data.length);
  if (handle === 0) throw new Error("clickhouse_create_buffer returned null");
  const dataView = view();
  const ptr = dataView.getUint32(handle, true);
  bytes().set(data, ptr);
  return handle;
}

function callUdf(name, inputBytes, rows) {
  const inputHandle = writeInput(inputBytes);
  try {
    const resultHandle = instance.exports[name](inputHandle, rows);
    if (resultHandle === 0) throw new Error(name + " returned null");
    const result = readBuffer(resultHandle);
    instance.exports.clickhouse_destroy_buffer(resultHandle);
    return result;
  } finally {
    instance.exports.clickhouse_destroy_buffer(inputHandle);
  }
}

function u16(value) {
  const buf = Buffer.alloc(2);
  buf.writeUInt16LE(value, 0);
  return buf;
}

function i32(value) {
  const buf = Buffer.alloc(4);
  buf.writeInt32LE(value, 0);
  return buf;
}

function encodeVarint(value) {
  const out = [];
  while (value >= 0x80) {
    out.push((value & 0x7f) | 0x80);
    value >>= 7;
  }
  out.push(value);
  return Buffer.from(out);
}

function encodeString(value) {
  const data = Buffer.from(value, "utf8");
  return Buffer.concat([encodeVarint(data.length), data]);
}

function decodeVarint(buffer, position) {
  let value = 0;
  let shift = 0;
  while (true) {
    const byte = buffer[position++];
    value |= (byte & 0x7f) << shift;
    if ((byte & 0x80) === 0) break;
    shift += 7;
  }
  return [value, position];
}

function decodeStringRows(buffer, rows) {
  const result = [];
  let position = 0;
  for (let i = 0; i < rows; i++) {
    let length;
    [length, position] = decodeVarint(buffer, position);
    result.push(buffer.slice(position, position + length).toString("utf8"));
    position += length;
  }
  if (position !== buffer.length) throw new Error("trailing bytes in result");
  return result;
}

function dayNumber(year, month, day) {
  return Math.floor(Date.UTC(year, month - 1, day) / 86400000);
}

let passed = 0;

function check(condition, message) {
  if (!condition) {
    throw new Error("assertion failed: " + message);
  }
  passed++;
}

function checkEqual(actual, expected, message) {
  const a = JSON.stringify(actual);
  const e = JSON.stringify(expected);
  if (a !== e) {
    throw new Error("assertion failed: " + message + "\n  actual:   " + a + "\n  expected: " + e);
  }
  passed++;
}

function expectThrow(fn, expectedText) {
  lastThrown = null;
  let thrown = null;
  try {
    fn();
  } catch (error) {
    thrown = error;
  }
  if (!thrown) throw new Error("expected an exception containing: " + expectedText);
  if (!lastThrown || !lastThrown.includes(expectedText)) {
    throw new Error("unexpected exception text: " + lastThrown);
  }
  passed++;
}

// to_lunar: (Date32) -> Tuple(year UInt16, month UInt8, day UInt8, is_leap_month Bool, solar_term UInt8, is_lunar_uncertain Bool, is_solar_term_uncertain Bool, is_big_month Bool)
function parseLunarResult(buffer, rows) {
  const result = [];
  let position = 0;
  for (let i = 0; i < rows; i++) {
    result.push({
      year: buffer.readUInt16LE(position),
      month: buffer.readUInt8(position + 2),
      day: buffer.readUInt8(position + 3),
      is_leap: buffer.readUInt8(position + 4) === 1,
      solar_term: buffer.readUInt8(position + 5),
      is_lunar_uncertain: buffer.readUInt8(position + 6) === 1,
      is_solar_term_uncertain: buffer.readUInt8(position + 7) === 1,
      is_big_month: buffer.readUInt8(position + 8) === 1,
    });
    position += 9;
  }
  if (position !== buffer.length) throw new Error("trailing bytes in to_lunar result");
  return result;
}

{
  const dates = [
    [2025, 1, 29],
    [2023, 3, 22],
    [2023, 2, 20],
    [2057, 9, 28],
    [1901, 1, 1],
    [2100, 12, 31],
    [2025, 2, 3],
    [2025, 3, 5],
    [2051, 3, 20],
    [2051, 3, 19],
    [2051, 3, 21],
    [2057, 8, 30],
  ];
  const input = Buffer.concat(dates.map(([y, m, d]) => i32(dayNumber(y, m, d))));
  const output = callUdf("to_lunar", input, dates.length);
  checkEqual(parseLunarResult(output, dates.length), [
    { year: 2025, month: 1, day: 1, is_leap: false, solar_term: 0, is_lunar_uncertain: false, is_solar_term_uncertain: false, is_big_month: true },
    { year: 2023, month: 2, day: 1, is_leap: true, solar_term: 0, is_lunar_uncertain: false, is_solar_term_uncertain: false, is_big_month: false },
    { year: 2023, month: 2, day: 1, is_leap: false, solar_term: 0, is_lunar_uncertain: false, is_solar_term_uncertain: false, is_big_month: true },
    { year: 2057, month: 9, day: 1, is_leap: false, solar_term: 0, is_lunar_uncertain: true, is_solar_term_uncertain: false, is_big_month: true },
    { year: 1900, month: 11, day: 11, is_leap: false, solar_term: 0, is_lunar_uncertain: false, is_solar_term_uncertain: false, is_big_month: false },
    { year: 2100, month: 12, day: 1, is_leap: false, solar_term: 0, is_lunar_uncertain: false, is_solar_term_uncertain: false, is_big_month: false },
    { year: 2025, month: 1, day: 6, is_leap: false, solar_term: 3, is_lunar_uncertain: false, is_solar_term_uncertain: false, is_big_month: true },
    { year: 2025, month: 2, day: 6, is_leap: false, solar_term: 5, is_lunar_uncertain: false, is_solar_term_uncertain: false, is_big_month: false },
    { year: 2051, month: 2, day: 8, is_leap: false, solar_term: 6, is_lunar_uncertain: false, is_solar_term_uncertain: true, is_big_month: false },
    { year: 2051, month: 2, day: 7, is_leap: false, solar_term: 0, is_lunar_uncertain: false, is_solar_term_uncertain: true, is_big_month: false },
    { year: 2051, month: 2, day: 9, is_leap: false, solar_term: 0, is_lunar_uncertain: false, is_solar_term_uncertain: true, is_big_month: false },
    { year: 2057, month: 8, day: 1, is_leap: false, solar_term: 0, is_lunar_uncertain: true, is_solar_term_uncertain: false, is_big_month: false },
  ], "to_lunar known dates");
}

{
  expectThrow(() => callUdf("to_lunar", i32(dayNumber(1900, 12, 31)), 1), "outside the supported Gregorian range");
  expectThrow(() => callUdf("to_lunar", i32(dayNumber(2101, 1, 1)), 1), "outside the supported Gregorian range");
  expectThrow(() => callUdf("to_lunar", Buffer.alloc(3), 1), "invalid RowBinary input buffer size");
}

// from_lunar: (year UInt16, month UInt8, day UInt8, is_leap_month Bool) -> Date32
{
  const rows = [
    [2025, 1, 1, 0],
    [2023, 2, 1, 1],
    [2023, 2, 1, 0],
    [1900, 11, 11, 0],
    [2100, 12, 1, 0],
  ];
  const input = Buffer.concat(rows.map(([y, m, d, leap]) =>
    Buffer.concat([u16(y), Buffer.from([m, d, leap])])
  ));
  const output = callUdf("from_lunar", input, rows.length);
  const decoded = [];
  for (let i = 0; i < rows.length; i++) decoded.push(output.readInt32LE(i * 4));
  checkEqual(decoded, [
    dayNumber(2025, 1, 29),
    dayNumber(2023, 3, 22),
    dayNumber(2023, 2, 20),
    dayNumber(1901, 1, 1),
    dayNumber(2100, 12, 31),
  ], "from_lunar known dates");
}

{
  expectThrow(() => callUdf("from_lunar", Buffer.concat([u16(2025), Buffer.from([2, 1, 1])]), 1), "does not exist");
  expectThrow(() => callUdf("from_lunar", Buffer.concat([u16(2025), Buffer.from([1, 1, 2])]), 1), "must be 0 or 1");
  expectThrow(() => callUdf("from_lunar", Buffer.concat([u16(1900), Buffer.from([11, 10, 0])]), 1), "outside the supported range");
}

// format_lunar: (Date32, format String) -> String
function formatRows(rows) {
  const input = Buffer.concat(rows.map(({ day, format }) =>
    Buffer.concat([i32(day), encodeString(format)])
  ));
  return decodeStringRows(callUdf("format_lunar", input, rows.length), rows.length);
}

{
  const result = formatRows([
    { day: dayNumber(2025, 1, 29), format: "%lY年%lM%lD" },
    { day: dayNumber(2023, 3, 22), format: "%lY年%lM%lD" },
    { day: dayNumber(2025, 1, 29), format: "%lG年(%lZ) %gY-%gm-%gd" },
    { day: dayNumber(2024, 2, 9), format: "%lM%lD" },
    { day: dayNumber(2025, 1, 29), format: "%lY%%" },
    { day: dayNumber(2025, 2, 3), format: "%lY年%lM%lD %lT" },
    { day: dayNumber(2025, 3, 5), format: "%lT" },
    { day: dayNumber(2025, 1, 29), format: "%lT" },
    { day: dayNumber(1901, 1, 1), format: "%lY-%lM-%lD" },
    { day: dayNumber(2101, 1, 1), format: "%lY-%lM-%lD" },
    { day: dayNumber(1900, 12, 31), format: "%lY年%lM%lD" },
    { day: dayNumber(2025, 1, 29), format: "%lY年%lM%lD %lbM/大月/小月/" },
    { day: dayNumber(2023, 3, 22), format: "%lbM/大月/小月/" },
    { day: dayNumber(2057, 9, 28), format: "%lY年%lM%lD%lbD/不确定//" },
    { day: dayNumber(2051, 3, 20), format: "%lT%lbS/可能是//" },
    { day: dayNumber(2051, 3, 19), format: "%lT%lbS/可能是//" },
    { day: dayNumber(2025, 1, 29), format: "%lbD/不确定//%lbS/可能是//" },
    { day: dayNumber(2025, 1, 29), format: "%lbM~大月~小月~" },
    { day: dayNumber(2025, 1, 29), format: "%lM%lbM/大/小/" },
    { day: dayNumber(2025, 1, 29), format: "%lbM/%lM大/%lM小/" },
    { day: dayNumber(2023, 3, 22), format: "%lbM/%lM大/%lM小/" },
    { day: dayNumber(2057, 9, 28), format: "%lbD/日期可能偏差一天//" },
    { day: dayNumber(2025, 1, 29), format: "a%x b%" },
    { day: dayNumber(2025, 1, 29), format: "%lbM?大月?小月?" },
    { day: dayNumber(2025, 1, 29), format: "%lbM/大月/小月" },
    { day: dayNumber(2025, 1, 29), format: "%lbM/A%lbT|X|Y/|" },
    { day: dayNumber(2025, 2, 3), format: "%lbM/A%lbT|X|Y/|" },
    { day: dayNumber(2025, 1, 29), format: "%lbB/月初//" },
    { day: dayNumber(2025, 1, 30), format: "%lbB/月初//" },
    { day: dayNumber(2025, 2, 27), format: "%lbE/月末//" },
    { day: dayNumber(2025, 2, 28), format: "%lbE/月末//" },
    { day: dayNumber(2025, 2, 3), format: "%lbT/节气//" },
    { day: dayNumber(2025, 1, 29), format: "%lbT/节气//" },
    { day: dayNumber(2025, 1, 29), format: "%gY-%gm-%gd %gA" },
    { day: dayNumber(2025, 2, 3), format: "%gA" },
    { day: dayNumber(1901, 1, 1), format: "%gA" },
    { day: dayNumber(2025, 1, 29), format: "%lP" },
    { day: dayNumber(2025, 2, 4), format: "%lP" },
    { day: dayNumber(2025, 2, 12), format: "%lP" },
    { day: dayNumber(2025, 2, 19), format: "%lP" },
    { day: dayNumber(2025, 2, 26), format: "%lP" },
    { day: dayNumber(2025, 2, 27), format: "%lD%lP" },
  ]);
  checkEqual(result, [
    "二〇二五年正月初一",
    "二〇二三年闰二月初一",
    "乙巳年(蛇) 2025-1-29",
    "腊月三十",
    "二〇二五%",
    "二〇二五年正月初六 立春",
    "惊蛰",
    "",
    "一九〇〇-冬月-十一",
    "",
    "",
    "二〇二五年正月初一 大月",
    "小月",
    "二〇五七年九月初一不确定",
    "春分可能是",
    "可能是",
    "",
    "大月",
    "正月大",
    "%lM大",
    "%lM小",
    "日期可能偏差一天",
    "a%x b%",
    "%lbM?大月?小月?",
    "%lbM/大月/小月",
    "%lbM/AY/",
    "%lbM/AX",
    "月初",
    "",
    "月末",
    "",
    "节气",
    "",
    "2025-1-29 星期三",
    "星期一",
    "星期二",
    "🌑",
    "🌓",
    "🌕",
    "🌗",
    "🌘",
    "三十🌑",
  ], "format_lunar examples");
}

// %throw marker: renders as empty string; throws WASM_ERROR on out-of-range dates.
{
  checkEqual(formatRows([
    { day: dayNumber(2025, 1, 29), format: "%lY年%lM%lD%throw" },
    { day: dayNumber(2025, 1, 29), format: "%%throw" },
    { day: dayNumber(2025, 1, 29), format: "%lbD/%throw//" },
    { day: dayNumber(2025, 1, 29), format: "%lbD/A/%throw/" },
  ]), [
    "二〇二五年正月初一",
    "%throw",
    "",
    "%throw",
  ], "%throw normal rendering and escapes");

  expectThrow(
    () => formatRows([{ day: dayNumber(2101, 1, 1), format: "%lY年%lM%lD%throw" }]),
    "2101-01-01 (Date32 day 47847)"
  );
  expectThrow(
    () => formatRows([{ day: dayNumber(1900, 12, 31), format: "%throw" }]),
    "1900-12-31 (Date32 day -25203)"
  );
  // Whole block fails if any row with %throw is out of range.
  expectThrow(
    () => formatRows([
      { day: dayNumber(2025, 1, 29), format: "%lM%throw" },
      { day: dayNumber(2101, 1, 1), format: "%lM%throw" },
    ]),
    "outside the supported Gregorian range"
  );

  // %%throw, or %throw inside a conditional branch, must NOT trigger throwing.
  checkEqual(formatRows([
    { day: dayNumber(2101, 1, 1), format: "%%throw" },
    { day: dayNumber(1900, 12, 31), format: "%lbD/%throw//" },
    { day: dayNumber(2101, 1, 1), format: "%lY年%lM%lD" },
  ]), [
    "",
    "",
    "",
  ], "escaped or branch-literal %throw returns empty string without throwing on out-of-range dates");
}

// Minimum 5-byte RowBinary rows (Date32 + empty string varint 0), including last row.
{
  checkEqual(formatRows([
    { day: dayNumber(2025, 1, 29), format: "" },
  ]), [""], "single row with empty format string");

  checkEqual(formatRows([
    { day: dayNumber(2025, 1, 29), format: "%lM" },
    { day: dayNumber(2023, 3, 22), format: "" },
  ]), ["正月", ""], "last row with empty format string does not fail the batch");

  checkEqual(formatRows([
    { day: dayNumber(2025, 1, 29), format: "" },
    { day: dayNumber(2023, 3, 22), format: "" },
    { day: dayNumber(2025, 1, 29), format: "" },
  ]), ["", "", ""], "all rows with empty format strings (15-byte total input)");
}

// Adjacent rows may share a format, but all calendar values are per row.
{
  const format = "%gY-%gm-%gd%gA %lbT/节气/平日/%lT%lT";
  checkEqual(formatRows([
    { day: dayNumber(2025, 2, 3), format },
    { day: dayNumber(2025, 2, 4), format },
    { day: dayNumber(2025, 3, 5), format },
    { day: dayNumber(2023, 3, 22), format: "%lM" },
    { day: dayNumber(2023, 2, 20), format: "%lM" },
    { day: dayNumber(2025, 2, 3), format: "%lD" },
    { day: dayNumber(2025, 2, 3), format: "" },
    { day: dayNumber(2025, 2, 3), format },
  ]), [
    "2025-2-3星期一 节气立春立春",
    "2025-2-4星期二 平日",
    "2025-3-5星期三 节气惊蛰惊蛰",
    "闰二月", "二月", "初六", "", "2025-2-3星期一 节气立春立春",
  ], "repeated and changing formats use each row's date");

  checkEqual(formatRows([
    { day: dayNumber(2025, 1, 29), format: "%lM%throw" },
    { day: dayNumber(2101, 1, 1), format: "%lbD/%throw//" },
    { day: dayNumber(2101, 1, 1), format: "%%throw" },
  ]), ["正月", "", ""], "strict mode resets when the format changes");
}

// Empty results, spare capacity and growing outputs share the same buffer ABI.
{
  for (const name of ["to_lunar", "from_lunar", "format_lunar"]) {
    checkEqual(callUdf(name, Buffer.alloc(0), 0).length, 0, name + " accepts zero rows");
  }
  const day = dayNumber(2025, 1, 29);
  const format = "%lY".repeat(64);
  checkEqual(formatRows([{ day, format }, { day, format }, { day, format: "%lM" }]),
    ["二〇二五".repeat(64), "二〇二五".repeat(64), "正月"], "multi-byte lengths after output growth");
}

// Parser complexity regression: long inputs must not cause exponential backtracking.
{
  const many = "%lbM/".repeat(5000) + "%lM";
  const start = Date.now();
  const result = formatRows([{ day: dayNumber(2025, 1, 29), format: many }]);
  const elapsed = Date.now() - start;
  check(Array.isArray(result) && result[0].endsWith("正月"), "long conditional input renders quickly");
  check(elapsed < 2000, "long conditional input finishes under 2s (took " + elapsed + "ms)");
}

console.log("WASM ABI tests passed: " + passed + " assertions");
