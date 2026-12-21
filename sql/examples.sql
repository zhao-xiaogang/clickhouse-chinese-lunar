-- Basic conversions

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

SELECT fromChineseLunarDate(toUInt16(2025), toUInt8(1), toUInt8(1), false);
-- 2025-01-29

SELECT fromChineseLunarDate(toUInt16(2023), toUInt8(2), toUInt8(1), true);
-- 2023-03-22

-- Formatting Date32 (Gregorian to lunar conversion is done inside the function)

SELECT formatChineseLunarDate(toDate32('2025-01-29'), '%lY年%lM%lD');
-- 二〇二五年正月初一

SELECT formatChineseLunarDate(toDate32('2025-01-29'), '%lG年(%lZ) %lM%lD，西元%gY年%gm月%gd日');
-- 乙巳年(蛇) 正月初一，西元2025年1月29日

SELECT formatChineseLunarDate(toDate32('2023-03-22'), '%zh-Hant%lY年%lM%lD');
-- 二〇二三年閏二月初一

SELECT formatChineseLunarDate(toDate32('2024-02-09'), '%lY年%lM%lD (%lG年%lZ)');
-- 二〇二三年腊月三十 (癸卯年兔)

SELECT formatChineseLunarDate(toDate32('2025-01-29'), '%gC年%gM%gD');
-- 二〇二五年一月二十九日

SELECT formatChineseLunarDate(toDate32('2025-02-03'), '%lY年%lM%lD %lT');
-- 二〇二五年正月初六 立春

SELECT formatChineseLunarDate(toDate32('2025-03-05'), '%zh-Hant%lT');
-- 驚蟄

SELECT formatChineseLunarDate(toDate32('2025-01-29'), '%ly-%lm-%ld %%');
-- 2025-1-1 %

SELECT formatChineseLunarDate(toDate32('2101-01-01'), '%lY年%lM%lD');
-- ''

SELECT toChineseLunarDate(toDate32('2023-02-20'));
-- (2023,2,1,false,0,false,false,true)

SELECT formatChineseLunarDate(toDate32('2025-01-29'), '%lY年%lM%lD %lbM/大月/小月/');
-- 二〇二五年正月初一 大月

SELECT formatChineseLunarDate(toDate32('2023-03-22'), '%lbM/大月/小月/');
-- 小月

SELECT formatChineseLunarDate(toDate32('2057-09-28'), '%lY年%lM%lD%lbD/不确定//');
-- 二〇五七年九月初一不确定

SELECT formatChineseLunarDate(toDate32('2051-03-20'), '%lT%lbS/可能是//');
-- 春分可能是

SELECT formatChineseLunarDate(toDate32('2025-01-29'), '%lbM/%lM大/%lM小/');
-- 正月大

SELECT formatChineseLunarDate(toDate32('2023-03-22'), '%lbM/%lM大/%lM小/');
-- 闰二月小

SELECT formatChineseLunarDate(toDate32('2057-09-28'), '%lbD/%lbM/%lM大/%lM小//无/');
-- 九月大

SELECT formatChineseLunarDate(toDate32('2025-01-29'), 'a%x b%');
-- a%x b%

SELECT formatChineseLunarDate(toDate32('2025-01-29'), '%lbM|大月|小月|');
-- 大月

SELECT formatChineseLunarDate(toDate32('2025-01-29'), '%lbB/月初//');
-- 月初

SELECT formatChineseLunarDate(toDate32('2025-02-27'), '%lbE/月末//');
-- 月末

SELECT formatChineseLunarDate(toDate32('2025-02-03'), '%lbT/节气//');
-- 节气

SELECT formatChineseLunarDate(toDate32('2024-01-11'), '%zh-Hant%lM');
-- 臘月

SELECT formatChineseLunarDate(toDate32('2025-01-29'), '%lY%zh-Hant%lM');
-- 二〇二五%zh-Hant正月

SELECT formatChineseLunarDate(toDate32('2025-01-29'), '%gY-%gm-%gd %gA');
-- 2025-1-29 星期三

SELECT formatChineseLunarDate(toDate32('2025-02-12'), '%lY年%lM%lD %lP');
-- 二〇二五年正月十五 🌕
