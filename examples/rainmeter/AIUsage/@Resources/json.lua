--
-- json.lua
--
-- Pure-Lua JSON decoder for Rainmeter skins
--

local json = {}

local escape_char_map = {
  ["\\"] = "\\",
  ["\""] = "\"",
  ["/"] = "/",
  ["b"] = "\b",
  ["f"] = "\f",
  ["n"] = "\n",
  ["r"] = "\r",
  ["t"] = "\t"
}

local function parse_string(str, i)
  local open_quote = str:sub(i, i)
  i = i + 1
  local j = i
  local parts = {}
  while j <= #str do
    local c = str:sub(j, j)
    if c == '"' then
      table.insert(parts, str:sub(i, j - 1))
      return table.concat(parts), j + 1
    elseif c == '\\' then
      table.insert(parts, str:sub(i, j - 1))
      local esc = str:sub(j + 1, j + 1)
      if escape_char_map[esc] then
        table.insert(parts, escape_char_map[esc])
        j = j + 2
      elseif esc == 'u' then
        local hex = str:sub(j + 2, j + 5)
        local code = tonumber(hex, 16)
        if code then
          if code <= 0x7F then
            table.insert(parts, string.char(code))
          elseif code <= 0x7FF then
            table.insert(parts, string.char(
              0xC0 + math.floor(code / 64),
              0x80 + (code % 64)
            ))
          else
            table.insert(parts, string.char(
              0xE0 + math.floor(code / 4096),
              0x80 + (math.floor(code / 64) % 64),
              0x80 + (code % 64)
            ))
          end
          j = j + 6
        else
          table.insert(parts, "\\u")
          j = j + 2
        end
      else
        table.insert(parts, esc)
        j = j + 2
      end
      i = j
    else
      j = j + 1
    end
  end
  error("Unterminated string starting at " .. i)
end

local function skip_whitespace(str, i)
  while i <= #str do
    local c = str:sub(i, i)
    if c == ' ' or c == '\t' or c == '\n' or c == '\r' then
      i = i + 1
    else
      break
    end
  end
  return i
end

local parse_value

local function parse_array(str, i)
  local res = {}
  i = i + 1
  i = skip_whitespace(str, i)
  if str:sub(i, i) == ']' then
    return res, i + 1
  end

  while i <= #str do
    local val, next_i = parse_value(str, i)
    table.insert(res, val)
    i = skip_whitespace(str, next_i)
    local c = str:sub(i, i)
    if c == ']' then
      return res, i + 1
    elseif c == ',' then
      i = skip_whitespace(str, i + 1)
    else
      error("Expected ']' or ',' at index " .. i)
    end
  end
  error("Unterminated array")
end

local function parse_object(str, i)
  local res = {}
  i = i + 1
  i = skip_whitespace(str, i)
  if str:sub(i, i) == '}' then
    return res, i + 1
  end

  while i <= #str do
    if str:sub(i, i) ~= '"' then
      error("Expected string key at index " .. i)
    end
    local key, next_i = parse_string(str, i)
    i = skip_whitespace(str, next_i)
    if str:sub(i, i) ~= ':' then
      error("Expected ':' after key at index " .. i)
    end
    i = skip_whitespace(str, i + 1)
    local val, val_next = parse_value(str, i)
    res[key] = val
    i = skip_whitespace(str, val_next)
    local c = str:sub(i, i)
    if c == '}' then
      return res, i + 1
    elseif c == ',' then
      i = skip_whitespace(str, i + 1)
    else
      error("Expected '}' or ',' at index " .. i)
    end
  end
  error("Unterminated object")
end

local function parse_number(str, i)
  local j = i
  while j <= #str do
    local c = str:sub(j, j)
    if c:match("[%d%.%+%-eE]") then
      j = j + 1
    else
      break
    end
  end
  local num_str = str:sub(i, j - 1)
  local num = tonumber(num_str)
  if num == nil then
    error("Invalid number: " .. num_str)
  end
  return num, j
end

parse_value = function(str, i)
  i = skip_whitespace(str, i)
  if i > #str then
    return nil, i
  end
  local c = str:sub(i, i)
  if c == '{' then
    return parse_object(str, i)
  elseif c == '[' then
    return parse_array(str, i)
  elseif c == '"' then
    return parse_string(str, i)
  elseif c == 't' and str:sub(i, i + 3) == 'true' then
    return true, i + 4
  elseif c == 'f' and str:sub(i, i + 4) == 'false' then
    return false, i + 5
  elseif c == 'n' and str:sub(i, i + 3) == 'null' then
    return nil, i + 4
  elseif c:match("[%d%-]") then
    return parse_number(str, i)
  else
    error("Unexpected character at " .. i .. ": " .. c)
  end
end

function json.decode(str)
  if type(str) ~= 'string' or str == '' then
    return nil, "empty string"
  end
  local ok, res = pcall(function()
    local val, _ = parse_value(str, 1)
    return val
  end)
  if not ok then
    return nil, res
  end
  return res
end

return json
