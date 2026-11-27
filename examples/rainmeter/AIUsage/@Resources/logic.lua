--
-- logic.lua
--
-- Shared data processing engine for Rainmeter AI Usage skins (Card.ini & Bar.ini)
--

local json = nil

local function log_to_file(msg)
    -- Debug logger (silent in production)
end

function Initialize()
    log_to_file("Initialize() called")
    local resources_path = SKIN:GetVariable('@')
    if not resources_path then
        log_to_file("ERROR: SKIN:GetVariable('@') returned nil")
        return
    end

    local ok, res = pcall(dofile, resources_path .. 'json.lua')
    if ok and res then
        json = res
        log_to_file("json.lua loaded successfully via dofile")
    else
        log_to_file("ERROR: Failed to load json.lua: " .. tostring(res))
    end
end

local function format_tokens(num)
    if not num or num == 0 then return '0' end
    if num >= 1000000000 then
        return string.format('%.1fB', num / 1000000000)
    elseif num >= 1000000 then
        return string.format('%.1fM', num / 1000000)
    elseif num >= 1000 then
        return string.format('%.1fK', num / 1000)
    else
        return tostring(math.floor(num))
    end
end

local function format_day_label(date_str, is_last)
    if is_last then
        return 'Now'
    end
    if not date_str or date_str == '' then return '--' end
    local y, m, d = date_str:match('(%d+)%-(%d+)%-(%d+)')
    if y and m and d then
        local t = os.time({year=tonumber(y), month=tonumber(m), day=tonumber(d), hour=12})
        if t then
            local w = tonumber(os.date('%w', t))
            local days = { [0]='Su', [1]='M', [2]='Tu', [3]='W', [4]='Th', [5]='F', [6]='Sa' }
            return days[w] or os.date('%a', t)
        end
    end
    return '--'
end

function Update()
    log_to_file("Update() called")
    if not json then
        Initialize()
        if not json then
            log_to_file("ERROR: No JSON parser")
            return 'No JSON parser'
        end
    end

    local raw = ''
    local measure_raw = SKIN:GetMeasure('MeasureRawJSON')
    if measure_raw then
        raw = measure_raw:GetStringValue() or ''
    end

    if not raw or raw == '' then
        log_to_file("WARN: MeasureRawJSON is empty, trying MeasureRawJSONParent...")
        local measure_parent = SKIN:GetMeasure('MeasureRawJSONParent')
        if measure_parent then
            local parent_val = measure_parent:GetStringValue() or ''
            log_to_file("MeasureRawJSONParent len: " .. tostring(#parent_val))
            if parent_val ~= '' then
                raw = parent_val
            end
        end
    end

    if not raw or raw == '' then
        log_to_file("WARN: Both measures returned empty string")
        if SKIN:GetMeter('MeterStatusDot') then
            SKIN:Bang('!SetOption', 'MeterStatusDot', 'Shape', 'Ellipse 4,4,4 | Fill Color #ColorStatusOffline# | StrokeWidth 0')
            SKIN:Bang('!UpdateMeter', 'MeterStatusDot')
        end
        return 'Empty JSON'
    end

    log_to_file("Raw JSON received, len: " .. tostring(#raw))

    local data, err = json.decode(raw)
    if not data or type(data) ~= 'table' then
        log_to_file("ERROR: JSON decode error: " .. tostring(err))
        if SKIN:GetMeter('MeterStatusDot') then
            SKIN:Bang('!SetOption', 'MeterStatusDot', 'Shape', 'Ellipse 4,4,4 | Fill Color #ColorStatusOffline# | StrokeWidth 0')
            SKIN:Bang('!UpdateMeter', 'MeterStatusDot')
        end
        return 'JSON decode error: ' .. tostring(err)
    end

    -- 1. Status online
    if SKIN:GetMeter('MeterStatusDot') then
        SKIN:Bang('!SetOption', 'MeterStatusDot', 'Shape', 'Ellipse 4,4,4 | Fill Color #ColorStatusOnline# | StrokeWidth 0')
    end

    -- 2. Metrics formatting
    local cost_num = tonumber(data.today_cost) or 0
    local tokens_num = tonumber(data.today_tokens) or 0
    local cache_num = tonumber(data.cache_hit_pct) or 0

    local cost_str = string.format('$%.2f', cost_num)
    local tokens_str = format_tokens(tokens_num)
    local cache_str = string.format('%.1f%%', cache_num)
    local updated_str = os.date('%H:%M')

    if SKIN:GetMeter('MeterTodayCost') then
        SKIN:Bang('!SetOption', 'MeterTodayCost', 'Text', cost_str)
    end

    if SKIN:GetMeter('MeterTodayTokens') then
        SKIN:Bang('!SetOption', 'MeterTodayTokens', 'Text', tokens_str)
    end

    if SKIN:GetMeter('MeterCacheHit') then
        SKIN:Bang('!SetOption', 'MeterCacheHit', 'Text', cache_str)
    end

    if SKIN:GetMeter('MeterLastUpdated') then
        SKIN:Bang('!SetOption', 'MeterLastUpdated', 'Text', updated_str)
    end

    if SKIN:GetMeter('MeterBarSummary') then
        local bar_summary = string.format('Today: %s   |   %s Tokens   |   Cache: %s', cost_str, tokens_str, cache_str)
        SKIN:Bang('!SetOption', 'MeterBarSummary', 'Text', bar_summary)
    end

    -- 3. 7-Day Timeline Processing
    local timeline = data.timeline or {}
    local total_days = #timeline
    local last_7 = {}

    for i = 6, 0, -1 do
        local idx = total_days - i
        if idx >= 1 and timeline[idx] then
            table.insert(last_7, timeline[idx])
        else
            table.insert(last_7, { date = '', tokens = 0, cost = 0 })
        end
    end

    local max_tokens = 0
    for _, item in ipairs(last_7) do
        local t = tonumber(item.tokens) or 0
        if t > max_tokens then max_tokens = t end
    end
    if max_tokens <= 0 then max_tokens = 1 end

    local color_today = SKIN:GetVariable('ColorBarToday') or '56,189,248,255'
    local color_past = SKIN:GetVariable('ColorBarPast') or '148,163,184,120'

    -- Card.ini 7-day bar chart
    if SKIN:GetMeter('MeterBarFill1') ~= nil then
        local max_h = 36
        for i = 1, 7 do
            local item = last_7[i]
            local val = tonumber(item.tokens) or 0
            local is_last = (i == 7)
            local bar_color = is_last and color_today or color_past

            local bar_h = 2
            if val > 0 then
                bar_h = math.max(3, math.floor((val / max_tokens) * max_h))
            end
            local y_offset = max_h - bar_h

            local meter_fill = 'MeterBarFill' .. i
            local meter_day = 'MeterBarDay' .. i

            SKIN:Bang('!SetOption', meter_fill, 'Shape', string.format('Rectangle 0,%d,20,%d,3 | Fill Color %s | StrokeWidth 0', y_offset, bar_h, bar_color))

            local day_text = format_day_label(item.date, is_last)
            SKIN:Bang('!SetOption', meter_day, 'Text', day_text)
            if is_last then
                SKIN:Bang('!SetOption', meter_day, 'FontColor', '#ColorAccent#')
            end
        end
    end

    -- Bar.ini mini sparkline
    if SKIN:GetMeter('MeterMiniBarFill1') ~= nil then
        local mini_max_h = 16
        for i = 1, 7 do
            local item = last_7[i]
            local val = tonumber(item.tokens) or 0
            local is_last = (i == 7)
            local bar_color = is_last and color_today or color_past

            local bar_h = 2
            if val > 0 then
                bar_h = math.max(2, math.floor((val / max_tokens) * mini_max_h))
            end
            local y_offset = mini_max_h - bar_h

            local meter_fill = 'MeterMiniBarFill' .. i
            SKIN:Bang('!SetOption', meter_fill, 'Shape', string.format('Rectangle 0,%d,4,%d,1 | Fill Color %s | StrokeWidth 0', y_offset, bar_h, bar_color))
        end
    end

    -- Update all meters in document order to properly recalculate relative (X=...R) positions
    SKIN:Bang('!UpdateMeter', '*')
    SKIN:Bang('!Redraw')

    log_to_file("Successfully rendered! Today: " .. cost_str .. ", " .. tokens_str .. " tokens, " .. cache_str .. " cache")
    return 'OK'
end
