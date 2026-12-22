-- Run once to warm up, then compare per-query times across repeated runs.
-- Vary dates and consume every result to avoid constant folding and large output.

WITH toDate32('1901-01-01') + toInt32(number % 73049) AS d
SELECT 'lunar', sum(length(formatChineseLunarDate(d, '%lY年%lM%lD')))
FROM numbers(1000000)
SETTINGS max_threads = 1, max_block_size = 65536;

WITH toDate32('1901-01-01') + toInt32(number % 73049) AS d
SELECT 'mixed_date', sum(length(formatChineseLunarDate(d, '%gY-%gm-%gd %gA %lM%lD %lbT/节气//%lT')))
FROM numbers(1000000)
SETTINGS max_threads = 1, max_block_size = 65536;

WITH toDate32('1901-01-01') + toInt32(number % 73049) AS d
SELECT 'alternating', sum(length(formatChineseLunarDate(d, if(number % 2, '%lY年%lM%lD', '%gY-%gm-%gd'))))
FROM numbers(1000000)
SETTINGS max_threads = 1, max_block_size = 65536;

WITH toDate32('1901-01-01') + toInt32(number % 73049) AS d
SELECT 'to', sum(cityHash64(toChineseLunarDate(d)))
FROM numbers(1000000)
SETTINGS max_threads = 1, max_block_size = 65536;

SELECT 'from', sum(toInt32(fromChineseLunarDate(
    toUInt16(1901 + intDiv(number, 336) % 199),
    toUInt8(1 + intDiv(number, 28) % 12),
    toUInt8(1 + number % 28),
    false)))
FROM numbers(1000000)
SETTINGS max_threads = 1, max_block_size = 65536;
