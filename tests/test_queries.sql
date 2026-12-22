WITH toChineseLunarDate(toDate32('2025-01-29')) AS t
SELECT toUInt8(tupleElement(t, 'year') = 2025 AND tupleElement(t, 'month') = 1 AND tupleElement(t, 'day') = 1
    AND NOT tupleElement(t, 'is_leap_month') AND NOT tupleElement(t, 'is_lunar_uncertain') AND NOT tupleElement(t, 'is_solar_term_uncertain'));

WITH toChineseLunarDate(toDate32('2023-03-22')) AS t
SELECT toUInt8(tupleElement(t, 'year') = 2023 AND tupleElement(t, 'month') = 2 AND tupleElement(t, 'day') = 1
    AND tupleElement(t, 'is_leap_month'));

WITH toChineseLunarDate(toDate32('2023-02-20')) AS t
SELECT toUInt8(tupleElement(t, 'year') = 2023 AND tupleElement(t, 'month') = 2 AND tupleElement(t, 'day') = 1
    AND NOT tupleElement(t, 'is_leap_month'));

WITH toChineseLunarDate(toDate32('1901-01-01')) AS t
SELECT toUInt8(tupleElement(t, 'year') = 1900 AND tupleElement(t, 'month') = 11 AND tupleElement(t, 'day') = 11);

WITH toChineseLunarDate(toDate32('2100-12-31')) AS t
SELECT toUInt8(tupleElement(t, 'year') = 2100 AND tupleElement(t, 'month') = 12 AND tupleElement(t, 'day') = 1);

SELECT toUInt8(tupleElement(toChineseLunarDate(toDate32('2057-09-28')), 'is_lunar_uncertain') = true);

SELECT toUInt8(tupleElement(toChineseLunarDate(toDate32('2057-10-28')), 'is_lunar_uncertain') = false);

SELECT toUInt8(toChineseLunarDate(toDate32('2025-01-29')) = toChineseLunarDate(toDate32('2025-01-29')));

SELECT toUInt8(fromChineseLunarDate(toUInt16(2025), toUInt8(1), toUInt8(1), false) = toDate32('2025-01-29'));

SELECT toUInt8(fromChineseLunarDate(toUInt16(2023), toUInt8(2), toUInt8(1), true) = toDate32('2023-03-22'));

SELECT toUInt8(fromChineseLunarDate(toUInt16(1900), toUInt8(11), toUInt8(11), false) = toDate32('1901-01-01'));

SELECT toUInt8(fromChineseLunarDate(toUInt16(2100), toUInt8(12), toUInt8(1), false) = toDate32('2100-12-31'));

SELECT toUInt8(fromChineseLunarDate(toUInt16(2057), toUInt8(9), toUInt8(1), false) = toDate32('2057-09-28'));

SELECT toUInt8(formatChineseLunarDate(toDate32('2025-01-29'), '%lY年%lM%lD') = '二〇二五年正月初一');

SELECT toUInt8(formatChineseLunarDate(toDate32('2023-03-22'), '%lY年%lM%lD') = '二〇二三年闰二月初一');

SELECT toUInt8(formatChineseLunarDate(toDate32('2025-01-29'), '%lG年(%lZ) %lM%lD，西元%gY年%gm月%gd日') = '乙巳年(蛇) 正月初一，西元2025年1月29日');

SELECT toUInt8(formatChineseLunarDate(toDate32('2024-02-09'), '%lY年%lM%lD (%lG年%lZ)') = '二〇二三年腊月三十 (癸卯年兔)');

SELECT toUInt8(formatChineseLunarDate(toDate32('2025-01-29'), '%gC年%gM%gD') = '二〇二五年一月二十九日');

SELECT toUInt8(formatChineseLunarDate(toDate32('2025-01-29'), '%ly-%lm-%ld %%') = '2025-1-1 %');

SELECT toUInt8(formatChineseLunarDate(toDate32('2025-02-03'), '%lY年%lM%lD %lT') = '二〇二五年正月初六 立春');

SELECT toUInt8(formatChineseLunarDate(toDate32('2025-01-29'), '%lT') = '');

SELECT toUInt8(formatChineseLunarDate(toDate32('2101-01-01'), '%lY-%lM-%lD') = '');

SELECT toUInt8(formatChineseLunarDate(toDate32('1900-12-31'), '%lY-%lM-%lD') = '');

SELECT toUInt8(formatChineseLunarDate(toDate32('2025-01-29'), '%lY年%lM%lD %lbM/大月/小月/') = '二〇二五年正月初一 大月');

SELECT toUInt8(formatChineseLunarDate(toDate32('2023-03-22'), '%lbM/大月/小月/') = '小月');

SELECT toUInt8(formatChineseLunarDate(toDate32('2057-09-28'), '%lY年%lM%lD%lbD/不确定//') = '二〇五七年九月初一不确定');

SELECT toUInt8(formatChineseLunarDate(toDate32('2051-03-20'), '%lT%lbS/可能是//') = '春分可能是');

SELECT toUInt8(formatChineseLunarDate(toDate32('2025-01-29'), '%lM%lbM/大/小/') = '正月大');

SELECT toUInt8(formatChineseLunarDate(toDate32('2023-03-22'), '%lM%lbM/大/小/') = '闰二月小');

SELECT toUInt8(formatChineseLunarDate(toDate32('2025-01-29'), '%lbM/%lM大/%lM小/') = '%lM大');

SELECT toUInt8(formatChineseLunarDate(toDate32('2025-01-29'), 'a%x b%') = 'a%x b%');

SELECT toUInt8(formatChineseLunarDate(toDate32('2025-01-29'), '%lbM?大月?小月?') = '%lbM?大月?小月?');

SELECT toUInt8(formatChineseLunarDate(toDate32('2025-01-29'), '%lbM/大月/小月') = '%lbM/大月/小月');

SELECT toUInt8(formatChineseLunarDate(toDate32('2025-01-29'), '%lbM|大月|小月|') = '大月');

SELECT toUInt8(formatChineseLunarDate(toDate32('2025-01-29'), '%lbM/A%lbT|X|Y/|') = '%lbM/AY/');

SELECT toUInt8(formatChineseLunarDate(toDate32('2025-02-03'), '%lbM/A%lbT|X|Y/|') = '%lbM/AX');

SELECT toUInt8(formatChineseLunarDate(toDate32('2025-01-29'), '%lbB/月初//') = '月初');

SELECT toUInt8(formatChineseLunarDate(toDate32('2025-01-30'), '%lbB/月初//') = '');

SELECT toUInt8(formatChineseLunarDate(toDate32('2025-02-27'), '%lbE/月末//') = '月末');

SELECT toUInt8(formatChineseLunarDate(toDate32('2025-02-28'), '%lbE/月末//') = '');

SELECT toUInt8(formatChineseLunarDate(toDate32('2025-02-03'), '%lbT/节气//') = '节气');

SELECT toUInt8(formatChineseLunarDate(toDate32('2025-01-29'), '%lbT/节气//') = '');

SELECT toUInt8(formatChineseLunarDate(toDate32('2025-01-29'), '%gY-%gm-%gd %gA') = '2025-1-29 星期三');

SELECT toUInt8(formatChineseLunarDate(toDate32('2025-01-19'), '%gA') = '星期日');

SELECT toUInt8(formatChineseLunarDate(toDate32('2025-01-29'), '%lY年%lM%lD%throw') = '二〇二五年正月初一');

SELECT toUInt8(formatChineseLunarDate(toDate32('2025-01-29'), '%%throw') = '%throw');

SELECT toUInt8(formatChineseLunarDate(toDate32('2025-01-29'), 'a%throwb') = 'ab');

SELECT toUInt8(formatChineseLunarDate(toDate32('2025-01-29'), '%lP') = '🌑');

SELECT toUInt8(formatChineseLunarDate(toDate32('2025-02-04'), '%lP') = '🌓');

SELECT toUInt8(formatChineseLunarDate(toDate32('2025-02-12'), '%lP') = '🌕');

SELECT toUInt8(formatChineseLunarDate(toDate32('2025-02-19'), '%lP') = '🌗');

SELECT toUInt8(formatChineseLunarDate(toDate32('2025-02-26'), '%lP') = '🌘');

SELECT toUInt8(formatChineseLunarDate(toDate32('2025-02-27'), '%lD%lP') = '三十🌑');

WITH toChineseLunarDate(toDate32('2025-02-03')) AS t
SELECT toUInt8(tupleElement(t, 'solar_term') = 3 AND tupleElement(t, 'day') = 6);

SELECT toUInt8(tupleElement(toChineseLunarDate(toDate32('2051-03-20')), 'is_lunar_uncertain') = false AND tupleElement(toChineseLunarDate(toDate32('2051-03-20')), 'is_solar_term_uncertain') = true AND tupleElement(toChineseLunarDate(toDate32('2051-03-20')), 'solar_term') = 6);

SELECT toUInt8(tupleElement(toChineseLunarDate(toDate32('2051-03-19')), 'solar_term') = 0 AND tupleElement(toChineseLunarDate(toDate32('2051-03-19')), 'is_solar_term_uncertain') = true);

SELECT toUInt8(tupleElement(toChineseLunarDate(toDate32('2100-12-31')), 'is_big_month') = false);

SELECT toUInt8(tupleElement(toChineseLunarDate(toDate32('2057-08-30')), 'is_lunar_uncertain') = true AND tupleElement(toChineseLunarDate(toDate32('2057-08-30')), 'is_big_month') = false);

SELECT toUInt8(formatChineseLunarDate(toDate32('2025-01-29'), '') = '');

SELECT toUInt8(formatChineseLunarDate(toDate32('2101-01-01'), '') = '');

SELECT toUInt8(groupArray(formatChineseLunarDate(toDate32('2025-01-29') + toInt32(number), if(number = 2, '', '%lM'))) = ['正月', '正月', '']) FROM numbers(3);
