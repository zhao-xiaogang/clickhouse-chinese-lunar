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
SELECT tupleElement(t, 'year') = 1900 AND tupleElement(t, 'month') = 11 AND tupleElement(t, 'day') = 11;

WITH toChineseLunarDate(toDate32('2100-12-31')) AS t
SELECT tupleElement(t, 'year') = 2100 AND tupleElement(t, 'month') = 12 AND tupleElement(t, 'day') = 1;

SELECT tupleElement(toChineseLunarDate(toDate32('2057-09-28')), 'is_lunar_uncertain') = true;

SELECT tupleElement(toChineseLunarDate(toDate32('2057-10-28')), 'is_lunar_uncertain') = false;

SELECT tupleElement(toChineseLunarDate(toDate32('2089-09-04')), 'is_lunar_uncertain') = true;

SELECT tupleElement(toChineseLunarDate(toDate32('2097-08-07')), 'is_lunar_uncertain') = true;

SELECT toChineseLunarDate(toDate32('2025-01-29')) = toChineseLunarDate(toDate32('2025-01-29'));

SELECT fromChineseLunarDate(toUInt16(2025), toUInt8(1), toUInt8(1), false) = toDate32('2025-01-29');

SELECT fromChineseLunarDate(toUInt16(2023), toUInt8(2), toUInt8(1), true) = toDate32('2023-03-22');

SELECT fromChineseLunarDate(toUInt16(1900), toUInt8(11), toUInt8(11), false) = toDate32('1901-01-01');

SELECT fromChineseLunarDate(toUInt16(2100), toUInt8(12), toUInt8(1), false) = toDate32('2100-12-31');

SELECT formatChineseLunarDate(toDate32('2025-01-29'), '%lY年%lM%lD') = '二〇二五年正月初一';

SELECT formatChineseLunarDate(toDate32('2023-03-22'), '%zh-Hant%lY年%lM%lD') = '二〇二三年閏二月初一';

SELECT formatChineseLunarDate(toDate32('2025-01-29'), '%lG年(%lZ) %lM%lD，西元%gY年%gm月%gd日') = '乙巳年(蛇) 正月初一，西元2025年1月29日';

SELECT formatChineseLunarDate(toDate32('2024-02-09'), '%lY年%lM%lD (%lG年%lZ)') = '二〇二三年腊月三十 (癸卯年兔)';

SELECT formatChineseLunarDate(toDate32('2025-01-29'), '%gC年%gM%gD') = '二〇二五年一月二十九日';

SELECT formatChineseLunarDate(toDate32('2025-01-29'), '%ly-%lm-%ld %%') = '2025-1-1 %';

WITH toChineseLunarDate(toDate32('2025-02-03')) AS t
SELECT tupleElement(t, 'solar_term') = 3 AND tupleElement(t, 'day') = 6;

WITH toChineseLunarDate(toDate32('2025-01-29')) AS t
SELECT tupleElement(t, 'solar_term') = 0;

SELECT formatChineseLunarDate(toDate32('2025-02-03'), '%lY年%lM%lD %lT') = '二〇二五年正月初六 立春';

SELECT formatChineseLunarDate(toDate32('2025-03-05'), '%zh-Hant%lT') = '驚蟄';

SELECT formatChineseLunarDate(toDate32('2025-01-29'), '%lT') = '';

SELECT tupleElement(toChineseLunarDate(toDate32('2051-03-20')), 'is_lunar_uncertain') = false AND tupleElement(toChineseLunarDate(toDate32('2051-03-20')), 'is_solar_term_uncertain') = true AND tupleElement(toChineseLunarDate(toDate32('2051-03-20')), 'solar_term') = 6;

SELECT tupleElement(toChineseLunarDate(toDate32('2051-03-23')), 'is_lunar_uncertain') = false AND tupleElement(toChineseLunarDate(toDate32('2051-03-23')), 'is_solar_term_uncertain') = false;

SELECT formatChineseLunarDate(toDate32('2101-01-01'), '%lY-%lM-%lD') = '';

SELECT tupleElement(toChineseLunarDate(toDate32('2021-12-21')), 'is_lunar_uncertain') = false AND tupleElement(toChineseLunarDate(toDate32('2021-12-21')), 'is_solar_term_uncertain') = false;

SELECT tupleElement(toChineseLunarDate(toDate32('2051-03-19')), 'solar_term') = 0 AND tupleElement(toChineseLunarDate(toDate32('2051-03-19')), 'is_solar_term_uncertain') = true;

SELECT tupleElement(toChineseLunarDate(toDate32('2051-03-21')), 'solar_term') = 0 AND tupleElement(toChineseLunarDate(toDate32('2051-03-21')), 'is_solar_term_uncertain') = true;

SELECT tupleElement(toChineseLunarDate(toDate32('2025-01-29')), 'is_big_month') = true;

SELECT tupleElement(toChineseLunarDate(toDate32('2023-03-22')), 'is_big_month') = false;

SELECT tupleElement(toChineseLunarDate(toDate32('2023-02-20')), 'is_big_month') = true;

SELECT tupleElement(toChineseLunarDate(toDate32('2100-12-31')), 'is_big_month') = false;

SELECT tupleElement(toChineseLunarDate(toDate32('2057-08-30')), 'is_lunar_uncertain') = true AND tupleElement(toChineseLunarDate(toDate32('2057-08-30')), 'is_big_month') = false;

SELECT tupleElement(toChineseLunarDate(toDate32('2057-08-29')), 'is_lunar_uncertain') = false;

SELECT formatChineseLunarDate(toDate32('2025-01-29'), '%lbM/大月/小月/') = '大月';

SELECT formatChineseLunarDate(toDate32('2023-03-22'), '%lbM/大月/小月/') = '小月';

SELECT formatChineseLunarDate(toDate32('2057-09-28'), '%lbD/不确定//') = '不确定';

SELECT formatChineseLunarDate(toDate32('2051-03-20'), '%lT%lbS/可能是//') = '春分可能是';

SELECT formatChineseLunarDate(toDate32('2025-01-29'), '%lbD/不确定//%lbS/可能是//') = '';

SELECT formatChineseLunarDate(toDate32('2025-01-29'), '%lbM/%lM大/%lM小/') = '正月大';

SELECT formatChineseLunarDate(toDate32('2023-03-22'), '%lbM/%lM大/%lM小/') = '闰二月小';

SELECT formatChineseLunarDate(toDate32('2057-09-28'), '%lbD/%lbM/%lM大/%lM小//无/') = '九月大';

SELECT formatChineseLunarDate(toDate32('2025-01-29'), 'a%x b%') = 'a%x b%';

SELECT formatChineseLunarDate(toDate32('2025-01-29'), '%lbM?大月?小月?') = '%lbM?大月?小月?';

SELECT formatChineseLunarDate(toDate32('2025-01-29'), '%lbM/大月/小月') = '%lbM/大月/小月';

SELECT formatChineseLunarDate(toDate32('2025-01-29'), '%lbM|大月|小月|') = '大月';

SELECT formatChineseLunarDate(toDate32('2025-01-29'), '%lbB/月初//') = '月初';

SELECT formatChineseLunarDate(toDate32('2025-01-30'), '%lbB/月初//') = '';

SELECT formatChineseLunarDate(toDate32('2025-02-27'), '%lbE/月末//') = '月末';

SELECT formatChineseLunarDate(toDate32('2025-02-28'), '%lbE/月末//') = '';

SELECT formatChineseLunarDate(toDate32('2025-02-03'), '%lbT/节气//') = '节气';

SELECT formatChineseLunarDate(toDate32('2025-01-29'), '%lbT/节气//') = '';

SELECT formatChineseLunarDate(toDate32('2023-03-22'), '%zh-Hans%lY年%lM%lD') = '二〇二三年闰二月初一';

SELECT formatChineseLunarDate(toDate32('2024-01-11'), '%zh-Hant%lM') = '臘月';

SELECT formatChineseLunarDate(toDate32('2024-02-09'), '%lY%zh-Hant%lM%lD') = '二〇二三%zh-Hant腊月三十';

SELECT formatChineseLunarDate(toDate32('2025-01-29'), '%zh-Hant') = '';

SELECT formatChineseLunarDate(toDate32('2025-01-29'), '%gY-%gm-%gd %gA') = '2025-1-29 星期三';

SELECT formatChineseLunarDate(toDate32('2025-01-19'), '%gA') = '星期日';

SELECT formatChineseLunarDate(toDate32('2057-09-28'), '%lbM/%lbD|是|否|/不是/') = '是';

SELECT formatChineseLunarDate(toDate32('2025-01-29'), '%lbM/%lbD|是|否|/不是/') = '否';

SELECT formatChineseLunarDate(toDate32('2023-03-22'), '%lbM/%lbD|是|否|/不是/') = '不是';

SELECT formatChineseLunarDate(toDate32('2023-03-22'), '%lbM/大/%lbD/是/否//') = '否';

SELECT formatChineseLunarDate(toDate32('2025-02-03'), '%lbM/%lbT/节气///大/') = '节气';

SELECT formatChineseLunarDate(toDate32('2025-01-29'), '%lbM/%lbM/%lbM/%lbM/%lbM/%lM//////////') = '正月';

SELECT formatChineseLunarDate(toDate32('2025-01-29'), '%lbM/%lbM/%lbM/%lbM/%lbM/%lbM/%lM////////////') = '%lbM/%lM//';

SELECT formatChineseLunarDate(toDate32('2025-01-29'), '%lP') = '🌑';

SELECT formatChineseLunarDate(toDate32('2025-02-04'), '%lP') = '🌓';

SELECT formatChineseLunarDate(toDate32('2025-02-12'), '%lP') = '🌕';

SELECT formatChineseLunarDate(toDate32('2025-02-19'), '%lP') = '🌗';

SELECT formatChineseLunarDate(toDate32('2025-02-26'), '%lP') = '🌘';

SELECT formatChineseLunarDate(toDate32('2025-02-27'), '%lD%lP') = '三十🌑';
