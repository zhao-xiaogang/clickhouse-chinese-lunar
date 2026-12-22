# ClickHouse 中国农历 WebAssembly UDF

基于 ClickHouse WebAssembly UDF（`ABI BUFFERED_V1` + `RowBinary`）实现三个相关联的中国农历函数：

1. `toChineseLunarDate(date)`：公历转农历，返回结构化 NamedTuple（含 24 节气字段）；
2. `fromChineseLunarDate(year, month, day, is_leap_month)`：农历转公历；
3. `formatChineseLunarDate(date, format)`：输入 `Date32`，内部换算农历并按占位符格式化为简体中文或数字表达。

## 支持范围与数据来源

- 公历支持范围：`1901-01-01` 至 `2100-12-31`；
- 农历数据来源：香港天文台（HKO）《公历与农历日期对照表》1901–2100：
  <https://www.hko.gov.hk/en/gts/time/conversion.htm>
- 生成脚本：`tools/generate_table.py`，从 HKO 逐年文本文件解析每月朔日、闰月、大小月和二十四节气；
- 数据校验：`tools/hko_sha256.txt` 保存了 200 个 HKO 原始文本文件的 SHA256，默认强制要求清单存在且 200 个条目齐全并逐一校验，清单缺失或条目不全直接报错；
  解析时还会逐日核对 HKO 1901–2100 全部 73,049 天的公历日期连续性，以及每天的农历日数字是否等于“当天日期减当月朔日加 1”，任一不符即报错中止。
- 表文件：`src/lunar_table.rs` 由生成脚本生成，请勿手工修改。

### 不确定标记 `is_lunar_uncertain` / `is_solar_term_uncertain`

HKO 对照表注明，远期月相和节气计算可能有几分钟误差；若新月（初一）或节气时间接近午夜，日期可能相差一天。以下临界情况会影响本函数的输出：

**农历不确定（临界新月，影响农历日期/大小月）**：`is_lunar_uncertain = true`

| 公历不确定区间 | 对应农历 |
| --- | --- |
| 2057-08-30 至 2057-10-27 | 2057 年八月、九月 |
| 2089-08-06 至 2089-10-03 | 2089 年七月、八月 |
| 2097-07-09 至 2097-09-05 | 2097 年六月、七月 |

临界新月前后相差一天时，不仅被影响月份的日期会平移，前一个月也会由小月变大月（或相反），因此前一个月的大小月标记同样不确定，两个月份都标为 `is_lunar_uncertain = true`。

**节气不确定（临界节气，±1 天窗口）**：`is_solar_term_uncertain = true`

| 公历不确定区间 | 临界节气 |
| --- | --- |
| 2051-03-19 至 2051-03-21 | 2051 年春分（表值 03-20） |
| 2083-02-02 至 2083-02-04 | 2083 年立春（表值 02-03） |
| 2084-03-18 至 2084-03-20 | 2084 年春分（表值 03-19） |

两个标记互相独立：农历不确定区间内的对应农历日期可能相差一天；节气不确定区间内农历日期通常确定，仅节气日期可能相差一天。正式日期最终以紫金山天文台届时出版的《中国天文年历》为准。

## 支持的 ClickHouse 版本

- 要求 **ClickHouse 26.8 或更高版本**；
- WebAssembly UDF（`LANGUAGE WASM`）属于实验特性，`DETERMINISTIC` 在 26.8 上生效（支持常量折叠），超出范围报错的实例在异常后会被重建；
- 服务端必须开启 `allow_experimental_webassembly_udf = true`，并使用 `wasmtime` 引擎（配置见下文部署章节）；
- 不支持 ClickHouse Cloud。

## 函数说明

### `toChineseLunarDate`

```sql
toChineseLunarDate(date Date32)
RETURNS Tuple(year UInt16, month UInt8, day UInt8, is_leap_month Bool, solar_term UInt8, is_lunar_uncertain Bool, is_solar_term_uncertain Bool, is_big_month Bool)
```

- `year`：农历年（`1900`–`2100`）；
- `is_leap_month`：是否为闰月；
- `is_big_month`：`true` 表示该农历月是大月（30 天），`false` 表示小月（29 天）；受临界新月影响时，该值需结合 `is_lunar_uncertain` 一起参考；
- `solar_term`：`UInt8`，0 表示当天不是节气，1–24 表示二十四节气，顺序为：

| 值 | 节气 | 值 | 节气 | 值 | 节气 |
| --- | --- | --- | --- | --- | --- |
| 1 | 小寒 | 9 | 立夏 | 17 | 白露 |
| 2 | 大寒 | 10 | 小满 | 18 | 秋分 |
| 3 | 立春 | 11 | 芒种 | 19 | 寒露 |
| 4 | 雨水 | 12 | 夏至 | 20 | 霜降 |
| 5 | 惊蛰 | 13 | 小暑 | 21 | 立冬 |
| 6 | 春分 | 14 | 大暑 | 22 | 小雪 |
| 7 | 清明 | 15 | 立秋 | 23 | 大雪 |
| 8 | 谷雨 | 16 | 处暑 | 24 | 冬至 |

`solar_term` 是数字码，查询时可用 `transform` 映射成节气名（`0` 映射为空串）：

```sql
SELECT toChineseLunarDate(toDate32('2025-02-03')).solar_term AS code,
       transform(code,
           [1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24],
           ['小寒','大寒','立春','雨水','惊蛰','春分','清明','谷雨','立夏','小满','芒种','夏至',
            '小暑','大暑','立秋','处暑','白露','秋分','寒露','霜降','立冬','小雪','大雪','冬至'],
           '') AS solar_term_name;
-- code: 3, solar_term_name: 立春
```

示例：

```sql
SELECT toChineseLunarDate(toDate32('2025-01-29'));
-- (2025,1,1,false,0,false,false,true)

SELECT toChineseLunarDate(toDate32('2023-03-22'));
-- (2023,2,1,true,0,false,false,false)

SELECT toChineseLunarDate(toDate32('2057-09-28'));
-- (2057,9,1,false,0,true,false,true)

SELECT toChineseLunarDate(toDate32('2025-02-03'));
-- (2025,1,6,false,3,false,false,true)

SELECT toChineseLunarDate(toDate32('2051-03-20'));
-- (2051,2,8,false,6,false,true,false)
```

公历日期超出 `1901-01-01..2100-12-31` 时抛 `WASM_ERROR`。

### `fromChineseLunarDate`

```sql
fromChineseLunarDate(year UInt16, month UInt8, day UInt8, is_leap_month Bool)
RETURNS Date32
```

示例：

```sql
SELECT fromChineseLunarDate(toUInt16(2025), toUInt8(1), toUInt8(1), false);
-- 2025-01-29

SELECT fromChineseLunarDate(toUInt16(2023), toUInt8(2), toUInt8(1), true);
-- 2023-03-22
```

输入与校验规则：
- 农历 `year` 取值范围为 `1900`–`2100`，`month` 为 `1`–`12`，`day` 为 `1`–`30`；
- 换算出的公历日期必须落在 `1901-01-01..2100-12-31` 内。例如农历 `2100` 年十二月初一对应 `2100-12-31`，而十二月初二对应 `2101` 年，会报结果越界错误；
- 以下情况均抛 `WASM_ERROR`：年份越界、月份越界、日期越界、该年不存在该闰月、日期超过当月天数（小月无三十）、换算结果超出公历支持范围，以及 `is_leap_month` 底层字节不为 0/1。

本函数只按内置 HKO 主表校验和换算，不接收 `is_lunar_uncertain` 等不确定性字段，也不返回不确定标记。例如农历 2057 年九月初一始终按主表返回 `2057-09-28`。如果需要判断对应公历日期是否处于临界区间，请使用 `toChineseLunarDate` 返回的不确定性字段。

### `formatChineseLunarDate`

```sql
formatChineseLunarDate(
    date Date32,
    format String
) RETURNS String
```

- 第一参数为 `Date32`，第二参数为格式串 `String`，输出为简体中文；
- 输入日期超出 `1901-01-01..2100-12-31` 时默认返回空字符串 `''`（不抛异常）；若格式串包含生效的 `%throw` 占位符，则改为抛 `WASM_ERROR`（见下文 `%throw` 说明）；
- 格式串中的普通字符原样输出，`%%` 输出单个 `%`；
- 遇到无法解析的格式片段不会报错：从该处的 `%` 起按普通文本输出，并继续向后解析，因此片段后面的合法占位符仍会被替换。例如 `%x` 输出 `%x`，`%lbM?大月?小月?` 原样输出，`%lbM?%lY?` 中的 `%lY` 仍会被替换。

#### 占位符

农历字段使用 `%l` 前缀：

| 占位符 | 含义 | 示例 |
| --- | --- | --- |
| `%lY` | 农历年，中文数字 | 二〇二五 |
| `%ly` | 农历年，阿拉伯数字 | 2025 |
| `%lM` | 农历月名，自动带闰月前缀 | 正月、六月、闰六月、腊月 |
| `%lm` | 农历月，阿拉伯数字 | 1–12 |
| `%lL` | 闰月标记，非闰月为空 | 闰 / 空串 |
| `%lD` | 农历日，中文 | 初一、十一、廿九、三十 |
| `%ld` | 农历日，阿拉伯数字 | 1–30 |
| `%lG` | 年干支（按农历正月初一换年） | 乙巳 |
| `%lZ` | 生肖（按农历正月初一换年） | 蛇 |
| `%lT` | 节气名（仅节气日输出，否则为空） | 立春、惊蛰 |
| `%lP` | 月相符号（按农历日近似） | 🌑、🌓、🌕 |

月份十一、十二固定采用 `冬月`、`腊月`。当前版本只实现年干支和生肖，没有日干支、时辰和时干支。

月相 `%lP` 采用近似映射（仅为示意，不是精确天文月相）。下表为函数输出的实际符号：

| 农历日 | `%lP` 输出 | 月相含义 |
| --- | --- | --- |
| 初一、三十 | 🌑 | 朔 / 晦 |
| 初二至初六 | 🌒 | 娥眉月 |
| 初七至初八 | 🌓 | 上弦月 |
| 初九至十四 | 🌔 | 盈凸月 |
| 十五至十六 | 🌕 | 满月（望） |
| 十七至廿一 | 🌖 | 亏凸月 |
| 廿二至廿三 | 🌗 | 下弦月 |
| 廿四至廿九 | 🌘 | 残月 |

西元（公历）字段使用 `%g` 前缀：

| 占位符 | 含义 | 示例 |
| --- | --- | --- |
| `%gY` | 西元年，阿拉伯数字 | 2025 |
| `%gC` | 西元年，中文数字 | 二〇二五 |
| `%gm` | 西元月，阿拉伯数字 | 1–12 |
| `%gM` | 西元月，中文名 | 一月 … 十二月 |
| `%gd` | 西元日，阿拉伯数字 | 1–31 |
| `%gD` | 西元日，中文 | 一日 … 三十一日 |
| `%gA` | 星期几 | 星期一 … 星期日 |

#### 条件占位符 `%lbX`

用于按日期属性二选一输出文本：

| 占位符前缀 | 判断条件 |
| --- | --- |
| `%lbM` | `is_big_month`（大月为真） |
| `%lbD` | `is_lunar_uncertain`（农历日期/大小月不确定为真） |
| `%lbS` | `is_solar_term_uncertain`（节气日期不确定为真） |
| `%lbB` | 农历日是否为初一（`day == 1`） |
| `%lbE` | 是否为农历当月最后一天（大月第 30 天，小月第 29 天） |
| `%lbT` | 当天是否为二十四节气之一 |

语法规则：
- 完整格式为 `%lbX<分隔符>文本1<分隔符>文本2<分隔符>`，例如 `%lbM/大月/小月/`。条件为真输出文本1，为假输出文本2；
- 分隔符可使用 `/ | ~ @ # ^` 中的任意一个，同一条占位符内必须一致；文本1、文本2 可以为空，但不能包含当前这条占位符的分隔符。如果分支文本包含某个分隔符，换用另外 5 种分隔符即可；
- **文本1 和文本2 都是普通文本，只按字面输出，里面的 `%...` 序列不会被解析成占位符**。例如大月时 `'%lbM/%lM大/%lM小/'` 输出字面文本 `%lM大`。需要在分支前后拼接农历字段时，把公共部分写在条件占位符外面，例如 `'%lM%lbM/大/小/'` 输出 `正月大`；
- 更复杂的多条件组合建议放在外层 SQL 中，用 `if()` 等函数配合 `toChineseLunarDate` 返回的字段处理；
- 无法解析的 `%lb` 片段不会抛异常：从该处的 `%` 起按普通文本输出并继续向后扫描，因此不会吞掉后面的合法占位符。例如 `%lbM/A%lbT|X|Y/|` 中 `%lbM/` 因后续 `/` 数量不足而解析失败（输出字面 `%` 后继续），后面的 `%lbT|X|Y/|` 正常解析（真分支为 `X`，假分支为 `Y/`）：在节气日（如 2025-02-03）整体输出 `%lbM/AX`，在非节气日（如 2025-01-29）输出 `%lbM/AY/`。

#### 严格模式开关 `%throw`

`%throw` 是一个自身不输出任何字符的占位符，用作严格模式标记：
- 正常格式化时 `%throw` 被替换为空字符串，因此把 `%throw` 加在格式串末尾不会改变正常日期的输出；
- 当格式串包含**生效的顶层 `%throw`** 且该行日期超出支持范围（或内部换算失败）时，抛出 `WASM_ERROR`，错误信息中包含具体公历日期和 `Date32` 天数，例如：

  ```text
  2101-01-01 (Date32 day 47847): date is outside the supported Gregorian range 1901-01-01..2100-12-31
  ```

- 以下两种情况下的 `%throw` 都**不会触发抛错**：
  - 转义写法 `%%throw`：输出字面文本 `%throw`，且不触发严格模式；
  - `%throw` 位于 `%lbX` 的文本1/文本2 分支内部：它只是普通文本。
- 一旦触发抛错，整个查询会失败（ClickHouse 的 UDF 异常以查询为单位抛出），而不是只跳过越界的那一行。

示例：

```sql
SELECT formatChineseLunarDate(toDate32('2025-01-29'), '%lY年%lM%lD%throw');
-- 二〇二五年正月初一

SELECT formatChineseLunarDate(toDate32('2101-01-01'), '%lY年%lM%lD');
-- ''

SELECT formatChineseLunarDate(toDate32('2101-01-01'), '%lY年%lM%lD%throw');
-- 抛 WASM_ERROR: 2101-01-01 (Date32 day 47847): date is outside the supported Gregorian range ...
```

更多示例见 `sql/examples.sql`。

## 构建

依赖 Rust（需安装 `wasm32-unknown-unknown` target）：

```bash
cargo build --release --target wasm32-unknown-unknown
```

产物：

```
target/wasm32-unknown-unknown/release/chinese_lunar_wasm.wasm
```

重新生成农历表（未缓存或缓存文件 SHA256 与清单不符时会从 HKO 联网下载；已缓存且哈希匹配的文件直接复用）：

```bash
python3 tools/generate_table.py --cache-dir tmp/hko_calendar --output src/lunar_table.rs
```

下载内容先校验 SHA256、通过后再原子写入缓存，校验失败不会覆盖已有缓存文件。仅在处理自定义测试输入时可显式加 `--skip-checksum` 跳过清单与哈希校验（此时输出摘要里也会注明校验已跳过）。

## 部署到 ClickHouse

1. 服务端开启 WebAssembly UDF（实验特性，ClickHouse Cloud 不支持）：

```xml
<clickhouse>
    <allow_experimental_webassembly_udf>true</allow_experimental_webassembly_udf>
    <webassembly_udf_engine>wasmtime</webassembly_udf_engine>
</clickhouse>
```

2. 把 WASM 模块写入 `system.webassembly_modules`：

```bash
cat target/wasm32-unknown-unknown/release/chinese_lunar_wasm.wasm | clickhouse client -q "
  INSERT INTO system.webassembly_modules (name, code)
  SELECT 'chinese_lunar', code FROM input('code String') FORMAT RawBlob"
```

集群环境要保证每个节点都有同名模块；可以逐节点写入，或把 wasm 复制到各节点的 `user_scripts/wasm/`。

3. 创建三个函数：

```bash
clickhouse client --multiquery < sql/create_functions.sql
```

`sql/create_functions.sql` 的三个函数都带有 `SETTINGS webassembly_udf_enable_fuel = false`，用于关闭 ClickHouse 默认的 WASM 燃料计量。原因是：ClickHouse 默认每次调用燃料上限约为 `webassembly_udf_max_fuel * 1024`（约 1.024 亿指令），且默认 `webassembly_udf_max_input_block_size = 0` 会把整块（通常约 65,536 行）一次性传给模块；字符串格式化每行指令数较多，非 const 日期列超过约 1.6 万行一块就会报 `all fuel consumed by WebAssembly`（`WASM_ERROR`）。关闭燃料计量后大查询可直接运行（实测 200 万行格式化约 1.5–2.1 秒）。

关闭燃料计量不影响查询取消和超时中断：ClickHouse 通过 wasmtime 的 epoch interruption（`max_execution_time` / `KILL QUERY`）中断执行，该机制独立于燃料；同时本模块的格式化解析是单遍非递归实现，不存在死循环结构。如果你希望重新开启燃料限制，去掉函数 `SETTINGS` 中的 `webassembly_udf_enable_fuel = false`，并在查询级调小 `webassembly_udf_max_input_block_size`（例如 `4096`–`16384`）。

4. 运行示例：

```bash
clickhouse client --multiquery < sql/examples.sql
```

## 更新模块数据

WASM 模块运行在沙箱中，不能读取本地文件或网络。需要修正表数据或逻辑时：

1. 更新数据并重新编译 WASM 模块；
2. 以新名称上传模块（例如 `chinese_lunar_v2`），然后执行 `CREATE OR REPLACE FUNCTION ... FROM 'chinese_lunar_v2' :: ...` 切换三个函数。

不建议覆盖同名模块：内容不同的同名模块无法重复插入 `system.webassembly_modules`，而仍被 UDF 引用的模块也不能删除；同时建函数时模块的 `SHA256` 会被记录在函数定义中。切换完成后旧模块不再被引用，可用 `DELETE FROM system.webassembly_modules WHERE name = 'chinese_lunar'` 清理。

这样不需要升级 ClickHouse 二进制或重启服务，调用方 SQL 不变。注意各节点要同步更新模块和函数定义。

## 测试

- Rust 单元测试（覆盖已知日期、边界、全范围 1901–2100 往返、非法输入、格式化与占位符解析规则）：

```bash
cargo test
```

- WebAssembly ABI 测试（在 Node 中模拟 ClickHouse BUFFERED_V1 RowBinary 调用，覆盖 `%throw` 抛错路径）：

```bash
cargo build --release --target wasm32-unknown-unknown
node tests/wasm_abi_test.js
```

- ClickHouse SQL 正向用例（需已部署函数）：

```bash
clickhouse client --queries-file tests/test_queries.sql --format TSV > /tmp/lunar_test.out
diff -u tests/test_expected.tsv /tmp/lunar_test.out
```

- 性能测试覆盖固定农历格式、公历与节气组合、逐行交替格式和双向日期转换。每条查询使用单线程处理 100 万行。建议先预热一次，在相同环境下重复执行并比较各条查询耗时的中位数。

```bash
clickhouse client --time --queries-file tests/benchmark.sql 2>&1
```

`--time` 将耗时写到标准错误，查询结果写到标准输出。上面的 `2>&1` 将两者合并，追加 `| tee benchmark.log` 即可同时查看和保存。若要单独统计耗时，可分开保存两个输出流。

```bash
clickhouse client --time --queries-file tests/benchmark.sql > results.tsv 2> timings.txt
```

- ClickHouse SQL 异常与边界用例（校验 `%throw` 抛出的 `WASM_ERROR` 及错误消息内容）：

```bash
bash tests/test_errors.sh
# 也可传入 clickhouse client 参数，例如：bash tests/test_errors.sh --host 127.0.0.1
# 如需指定其他客户端命令，可通过环境变量 CH_CLIENT 覆盖（默认 clickhouse client）
```

CI（`.github/workflows/ci.yml`）在推送到 `main` 或提交 PR 时自动执行 `cargo fmt --check`、`cargo test`、WASM 构建与 Node ABI 测试，以及生成脚本语法检查；上述 ClickHouse 服务端 SQL 用例需在有 26.8+ 服务的环境运行。

## 目录结构

```
.github/workflows/ci.yml GitHub Actions 持续集成
Cargo.toml               Rust 包配置
src/lib.rs               WASM BUFFERED_V1 ABI 导出
src/lunar.rs             公历/农历转换核心逻辑
src/solar_terms.rs       24 节气查找、数字编码和名称
src/format.rs            简体中文格式化、条件占位符和 %throw 解析
src/lunar_table.rs       HKO 数据生成的月表（自动生成）
tools/generate_table.py  从 HKO 数据生成月表
tools/hko_sha256.txt     HKO 原始文件校验和
sql/create_functions.sql ClickHouse 函数定义
sql/examples.sql         示例查询
tests/wasm_abi_test.js   WASM ABI 测试
tests/test_queries.sql   ClickHouse SQL 正向测试
tests/benchmark.sql      ClickHouse 单线程性能测试
tests/test_expected.tsv  SQL 正向测试期望输出
tests/test_errors.sh     ClickHouse SQL 异常与边界测试
README.md                使用、格式、数据来源和部署说明
LICENSE                  Apache-2.0
```

## 限制

- WebAssembly UDF 在 ClickHouse 中仍是实验特性，要求 26.8+，需要开启配置，且不支持 ClickHouse Cloud；
- 参数类型需要精确匹配（`Date32`、`UInt16`、`UInt8`、`Bool`、`String`），传入 `Date`/`DateTime` 前请先 `toDate32(...)`；
- 三个函数公历结果均限制在 `1901-01-01` 至 `2100-12-31`；超出范围时 `toChineseLunarDate` 和 `fromChineseLunarDate` 抛 `WASM_ERROR`，`formatChineseLunarDate` 默认返回 `''`（带 `%throw` 时抛 `WASM_ERROR`）；
- 函数定义中默认关闭燃料计量（`webassembly_udf_enable_fuel = false`）以避免默认块大小下燃料耗尽报错；死循环防护依赖查询超时和手动取消（epoch interruption）；
- 仅支持年干支和生肖（正月初一换年），未实现日干支、时辰、时干支和法定假日；
- `is_big_month` 按 HKO 主表计算；最后一个支持月份 2100 年十二月为小月（29 天，次年中国农历正月初一为 2101-01-29）；
- `is_lunar_uncertain` 和 `is_solar_term_uncertain` 依赖于 HKO 的临界年份说明，正式结果最终以紫金山天文台《中国天文年历》为准；
- `fromChineseLunarDate` 输入参数不支持不确定性字段，始终使用主表结果。
