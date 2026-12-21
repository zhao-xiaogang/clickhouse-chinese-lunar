# ClickHouse 中国农历 WebAssembly UDF

基于 ClickHouse WebAssembly UDF（`ABI BUFFERED_V1` + `RowBinary`）实现三个相关联的中国农历函数：

1. `toChineseLunarDate(date)`：公历转农历，返回结构化 NamedTuple（含 24 节气字段）；
2. `fromChineseLunarDate(year, month, day, is_leap_month)`：农历转公历；
3. `formatChineseLunarDate(date, format)`：输入 `Date32`，内部换算农历并按 `%X` 占位符格式化为简/繁中文或数字表达。

## 支持范围与数据来源

- 公历支持范围：`1901-01-01` 至 `2100-12-31`；范围外抛 `WASM_ERROR`。
- 农历数据来源：香港天文台（HKO）《公历与农历日期对照表》1901–2100：
  <https://www.hko.gov.hk/en/gts/time/conversion.htm>
- 生成脚本：`tools/generate_table.py`，从 HKO 逐年文本文件解析每月朔日、闰月、大小月和二十四节气；
- 数据校验：`tools/hko_sha256.txt` 保存了 200 个 HKO 原始文本文件的 SHA256；生成时校验；
  已对 HKO 1901–2100 全部 73,049 天的农历日序做过逐日核对，结果一致。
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

两个标记互相独立：农历不确定区间内的对应农历日期可能相差一天；节气不确定区间内农历日期通常确定，仅节气日期可能相差一天。2021 年冬至已经发生并确定为 2021-12-21，因此不再标记为不确定。正式日期最终以紫金山天文台届时出版的《中国天文年历》为准。

## 支持的 ClickHouse 版本

- WebAssembly UDF（`LANGUAGE WASM`）在 ClickHouse 中属于实验特性，首次引入于 **26.3**（`v26.3.1.896-lts`，PR #88747）；
- 本项目使用的 `ABI BUFFERED_V1` 和 `RowBinary` 序列化随该特性提供，`DETERMINISTIC` 也可在该版本使用；
- 后续版本有若干 WebAssembly UDF 修复和改进（如 26.6 增加 AssemblyScript ABI 和 `Buffers` 序列化、26.8 修复空结果缓冲区导致的服务 abort、26.9 移除 WasmEdge 并只保留 `wasmtime`、增加输入块动态拆分），本项目不依赖这些新 ABI；
- 建议至少使用 **26.3 LTS 的最新补丁版本**，或直接使用 **26.8+**；当前在 **26.8.51.4** 上验证通过；
- 服务端必须开启 `allow_experimental_webassembly_udf = true`，且 `webassembly_udf_engine` 使用 `wasmtime`（默认值）；
- 不支持 ClickHouse Cloud。

## 函数说明

### `toChineseLunarDate`

```sql
toChineseLunarDate(date Date32)
RETURNS Tuple(year UInt16, month UInt8, day UInt8, is_leap_month Bool, solar_term UInt8, is_lunar_uncertain Bool, is_solar_term_uncertain Bool, is_big_month Bool)
```

- `is_big_month`：`Bool`，`true` 表示该农历月是大月（30 天），`false` 表示小月（29 天）；受临界新月影响时，该值与 `is_lunar_uncertain` 一起参考;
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

SELECT toChineseLunarDate(toDate32('2051-03-19'));
-- (2051,2,7,false,0,false,true,false)

SELECT toChineseLunarDate(toDate32('2023-02-20'));
-- (2023,2,1,false,0,false,false,true)
```

注意：WASM UDF 要求参数类型精确匹配，传入 `Date`/`DateTime` 时需先转成 `Date32`，例如 `toDate32(d)`。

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

非法输入（年份越界、月份越界、日期越界、该年不存在该闰月、日期超过当月天数等）抛 `WASM_ERROR` 并给出原因。

注意：`fromChineseLunarDate` 的输入参数不支持 `is_lunar_uncertain` / `is_solar_term_uncertain` 等不确定性字段。本函数只按内置 HKO 主表校验和换算，不接收不确定标记，也不返回不确定结果；例如农历 2057 年九月初一始终按主表返回 `2057-09-28`。如果需要判断某日期是否处于临界区间，请使用 `toChineseLunarDate` 返回的对应不确定性字段，或在外部结合临界年份表处理。

### `formatChineseLunarDate`

```sql
formatChineseLunarDate(
    date Date32,
    format String
) RETURNS String
```

- 第一参数为 `Date32`，函数内部完成公历到农历的转换；
- 支持范围与转换函数一致：公历 `1901-01-01` 至 `2100-12-31`；
- 输入日期超出支持范围时返回空字符串 `''`（不抛异常）；
- 格式串以 `%zh-Hans` 开头时强制使用简体并移除该前缀，以 `%zh-Hant` 开头时强制使用繁体并移除该前缀；
- `%zh-Hans` / `%zh-Hant` 只认开头位置，出现在中间或末尾时既不生效也不移除，按普通文本处理；
- 没有语言前缀时使用编译时默认语言：可通过环境变量 `CHINESE_LUNAR_DEFAULT_LOCALE` 指定（识别 `zh-Hant`、`zh-TW`、`zh-HK`、`zh-MO` 等为繁体，其余或无法确定时默认简体）。WASM 沙箱无法在运行时读取服务器配置；当前 s103 部署按服务器语言 `zh` 使用简体默认值；
- `format` 中的普通字符原样输出，`%%` 输出 `%`；遇到无法解析的格式片段时不会报错，解析器把该处的 `%` 按普通文本输出后继续解析后续内容。

#### 占位符

农历字段使用 `%l` 前缀：

| 占位符 | 含义 | 示例 |
| --- | --- | --- |
| `%lY` | 农历年，中文数字 | 二〇二五 |
| `%ly` | 农历年，阿拉伯数字 | 2025 |
| `%lM` | 农历月名，自动带闰月前缀 | 正月、六月、闰六月、腊月 |
| `%lm` | 农历月，阿拉伯数字 | 1–12 |
| `%lL` | 闰月标记，非闰月为空 | 闰 / `''` |
| `%lD` | 农历日，中文 | 初一、十一、廿九、三十 |
| `%ld` | 农历日，阿拉伯数字 | 1–30 |
| `%lG` | 年干支 | 乙巳 |
| `%lZ` | 生肖 | 蛇 |
| `%lT` | 节气名（仅节气日输出，否则为空） | 立春、惊蛰 |
| `%lP` | 月相 emoji（按农历日近似） | 🌑、🌓、🌕 |
| `%lbM<d>大月<d>小月<d>` | 大月输出第一个文本，小月输出第二个文本 | 大月 / 小月 |
| `%lbD<d>不确定<d><d>` | `is_lunar_uncertain=true` 输出第一个文本，否则输出第二个文本 | 不确定 / `''` |
| `%lbS<d>可能是<d><d>` | `is_solar_term_uncertain=true` 输出第一个文本，否则输出第二个文本 | 可能是 / `''` |
| `%lbB<d>月初<d><d>` | 农历初一输出第一个文本，否则输出第二个文本 | 月初 / `''` |
| `%lbE<d>月末<d><d>` | 农历当月最后一天输出第一个文本，否则输出第二个文本 | 月末 / `''` |
| `%lbT<d>节气<d><d>` | 当天是二十四节气之一输出第一个文本，否则输出第二个文本 | 节气 / `''` |

条件占位符语法为 `%lbX<分隔符>真值文本<分隔符>假值文本<分隔符>`，分隔符可使用 `/ | ~ @ # ^` 中任意一个，且同一条占位符内必须一致；分支文本可以为空，但不能包含当前层的分隔符。

- 分支文本本身按格式串解析，支持嵌套条件占位符和其他占位符，例如 `%lbM/%lM大/%lM小/` 在大月输出 `正月大`，小月输出 `正月小`；
- 嵌套条件可使用与外层不同或相同的分隔符，例如 `%lbM/%lbD|是|否|/不是/`，嵌套条件也可以出现在假值分支中；
- 最多支持 5 层嵌套；第 6 层及以上的条件占位符整体按普通文本原样输出；
- 格式串是有限的静态字符串，解析时每次都会向前推进，不存在自引用或运行时生成新格式串，因此不会死循环；嵌套深度上限用于防止过深递归；
- 无法解析的格式片段不会抛异常：解析器从该处的 `%` 起按普通文本输出，并继续解析后续内容。例如 `%x` 输出 `%x`，`a%x b%` 输出 `a%x b%`，`%lbM?大月?小月?` 输出 `%lbM?大月?小月?`（`?` 不是合法分隔符）；`%%` 仍输出单个 `%`。若畸形条件占位符后面还有合法占位符，后面的占位符仍会正常替换。

- `%lbM` 对应 `is_big_month`：大月/小月；
- `%lbD` 对应 `is_lunar_uncertain`：农历日期/大小月是否不确定；
- `%lbS` 对应 `is_solar_term_uncertain`：节气日期是否不确定；
- `%lbB` 判断农历日是否为初一（day == 1）；
- `%lbE` 判断是否为农历当月最后一天（大月第 30 天，小月第 29 天）；
- `%lbT` 判断当天是否为二十四节气之一（`solar_term != 0`）。

月相 `%lP` 采用近似映射（仅为示意，不是精确天文月相）：

| 农历日 | 月相 emoji |
| --- | --- |
| 初一 | 🌑 |
| 初二至初六 | 🌒 |
| 初七至初八 | 🌓 |
| 初九至十四 | 🌔 |
| 十五至十六 | 🌕 |
| 十七至廿一 | 🌖 |
| 廿二至廿三 | 🌗 |
| 廿四至廿九 | 🌘 |
| 三十 | 🌑 |

当前版本没有实现时辰（子丑寅卯等）和时干支。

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

繁体模式下自动使用 `臘月`、`閏`、`驚蟄`、`穀雨`、`小滿`、`芒種`、`處暑`，以及生肖 `龍`、`馬`、`雞`、`豬`。`%lT` 按日期自动查节气表。当前版本没有实现日干支；月份十一、十二采用 `冬月`、`腊月`。

示例：

```sql
SELECT formatChineseLunarDate(toDate32('2025-01-29'), '%lY年%lM%lD');
-- 二〇二五年正月初一

SELECT formatChineseLunarDate(toDate32('2025-01-29'), '%gY-%gm-%gd %gA');
-- 2025-1-29 星期三

SELECT formatChineseLunarDate(toDate32('2025-02-12'), '%lY年%lM%lD %lP');
-- 二〇二五年正月十五 🌕

SELECT formatChineseLunarDate(toDate32('2025-02-03'), '%lY年%lM%lD %lT');
-- 二〇二五年正月初六 立春

SELECT formatChineseLunarDate(toDate32('2025-01-29'), '%lY年%lM%lD %lbM/大月/小月/');
-- 二〇二五年正月初一 大月

SELECT formatChineseLunarDate(toDate32('2057-09-28'), '%lY年%lM%lD%lbD/不确定//');
-- 二〇五七年九月初一不确定

SELECT formatChineseLunarDate(toDate32('2051-03-20'), '%lT%lbS/可能是//');
-- 春分可能是

SELECT formatChineseLunarDate(toDate32('2025-01-29'), '%lbM/%lM大/%lM小/');
-- 正月大

SELECT formatChineseLunarDate(toDate32('2057-09-28'), '%lbD/%lbM/%lM大/%lM小//无/');
-- 九月大

SELECT formatChineseLunarDate(toDate32('2025-01-29'), 'a%x b%');
-- a%x b%

SELECT formatChineseLunarDate(toDate32('2023-03-22'), '%zh-Hant%lY年%lM%lD');
-- 二〇二三年閏二月初一

SELECT formatChineseLunarDate(toDate32('2025-01-29'), '%lG年(%lZ) %lM%lD，西元%gY年%gm月%gd日');
-- 乙巳年(蛇) 正月初一，西元2025年1月29日
```

更多示例见 `sql/examples.sql`。

## 构建

依赖 Rust（已安装 `wasm32-unknown-unknown` target）：

```bash
cargo build --release --target wasm32-unknown-unknown
```

如需把默认语言设为繁体，可在编译时指定：

```bash
CHINESE_LUNAR_DEFAULT_LOCALE=zh-Hant cargo build --release --target wasm32-unknown-unknown
```

产物：

```
target/wasm32-unknown-unknown/release/chinese_lunar_wasm.wasm
```

重新生成农历表（需要联网下载 HKO 文件，或提前缓存到目录）：

```bash
python3 tools/generate_table.py --cache-dir tmp/hko_calendar --output src/lunar_table.rs
```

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

集群环境参考 ClickHouse WASM UDF 文档，保证每个节点都有同名模块；可以逐节点写入，或把 wasm 复制到各节点的 `user_scripts/wasm/`。

3. 创建三个函数：

```bash
clickhouse client --multiquery < sql/create_functions.sql
```

4. 运行示例：

```bash
clickhouse client --multiquery < sql/examples.sql
```

## 更新临界年份数据（不升级 ClickHouse）

WASM 模块运行在沙箱中，不能读取本地文件或网络。需要修正 2051/2057/2089/2097 等年份时：

1. 更新生成脚本的输入数据或 `src/lunar_table.rs`；
2. 重新编译新的 WASM 模块，以新名称上传，例如 `chinese_lunar_v2`；
3. 使用 `CREATE OR REPLACE FUNCTION ... FROM 'chinese_lunar_v2' :: ...` 切换三个函数。

这样不需要升级 ClickHouse 二进制或重启服务，调用方 SQL 不变。注意各节点要同步更新模块和函数定义。

## 测试

- Rust 单元测试（覆盖已知日期、边界、全范围 1901–2100 往返、非法输入、格式化）：

```bash
cargo test
```

- WebAssembly ABI 测试（在 Node 中模拟 ClickHouse BUFFERED_V1 RowBinary 调用）：

```bash
cargo build --release --target wasm32-unknown-unknown
node tests/wasm_abi_test.js
```

- ClickHouse SQL 用例：

```bash
clickhouse client --queries-file tests/test_queries.sql --format TSV > /tmp/lunar_test.out
diff -u tests/test_expected.tsv /tmp/lunar_test.out
```

## 目录结构

```
Cargo.toml               Rust 包配置
src/lib.rs               WASM BUFFERED_V1 ABI 导出
src/lunar.rs             公历/农历转换核心逻辑
src/solar_terms.rs       24 节气查找、数字编码和简繁名称
src/format.rs            %X 中文格式化实现
src/lunar_table.rs       HKO 数据生成的月表（自动生成）
tools/generate_table.py  从 HKO 数据生成月表
tools/hko_sha256.txt     HKO 原始文件校验和
sql/create_functions.sql ClickHouse 函数定义
sql/examples.sql         示例查询
tests/wasm_abi_test.js   WASM ABI 测试
tests/test_queries.sql   ClickHouse SQL 测试
tests/test_expected.tsv  SQL 测试期望输出
README.md                使用、格式、数据来源和部署说明
LICENSE                  Apache-2.0
```

## 限制

- WebAssembly UDF 在 ClickHouse 中仍是实验特性，需要开启配置，且不支持 ClickHouse Cloud；
- 参数类型需要精确匹配（`Date32`、`UInt16`、`UInt8`、`Bool`、`String`）；
- 三个函数均支持公历 `1901-01-01` 至 `2100-12-31`；`formatChineseLunarDate` 超出范围返回空字符串；
- 仅支持年干支和生肖，暂未实现日干支、时辰、时干支、法定假日；
- `is_big_month` 按 HKO 主表计算；最后一个支持月份 2100 年十二月为小月（29 天，次年中国农历正月初一为 2101-01-29）；
- `is_lunar_uncertain` 和 `is_solar_term_uncertain` 依赖于所选数据源 HKO 的临界年份说明，正式结果最终以紫金山天文台《中国天文年历》为准；
- `fromChineseLunarDate` 输入参数不支持任何不确定性字段，始终使用主表结果。
