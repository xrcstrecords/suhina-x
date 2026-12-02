-- SPDX-License-Identifier: CC0-1.0
--
-- The Intech Studio Grid EN16 (sixteen endless encoders with push buttons, in a 4 x 4 grid) as a
-- Suhina surface program, on the module's factory configuration: page 1 turns the selected
-- device's dials, sixteen at a time; page 2 is a mixer for four tracks (volume, pan and two
-- sends, with mute, solo, arm and select on the pushes). Each value goes back to the module, so
-- an encoder with its MIDI receive on picks up where the session is and its light follows.
--
-- Suhina's own, written from public documentation alone (the repository's clean-room rules):
-- Intech Studio's public Grid documentation (docs.intech.studio) for the factory MIDI numbering
-- and the module's MIDI receive, and Intech Studio's public descriptions of its Ableton Live
-- setups for the layout. See README.md beside this file. Suhina content: CC0-1.0.

local ID = "intech-en16"
local ELEMENTS = 16
-- The factory configuration numbers a module's elements from CC 32, and its pages by channel:
-- page 1 on channel 1, page 2 on channel 2 for the module plugged into the computer. A push
-- sends a note on the same number.
local FIRST = 32
local DEVICE_PAGE, MIXER_PAGE = 0, 1
local TRACKS = 4

-- How many looks after a turn the script leaves an encoder's value to the encoder: writing a
-- value back while it turns resets the encoder's own count, and the next report would jump.
local SETTLE = 12

local grid, strips, selection = nil, nil, nil
local kinds = {}
local out = nil

-- The bank of sixteen dials, and the first of the four tracks the mixer page shows.
local bank, bank_device = 0, nil
local track_offset = 0

-- What each encoder last showed and recently reported, and how many looks a turn has left.
local values = {}
local recent = {}
local turning = {}

local function is_nil(value)
    return value == nil or value == suhina.null
end

local function clamp(value, low, high)
    return math.max(low, math.min(high, value))
end

-- Tracks ------------------------------------------------------------------------------------

local function column(index)
    if is_nil(grid) then
        return nil
    end
    return grid.tracks[track_offset + index + 1]
end

local function strip_of(index)
    local c = column(index)
    if c == nil or is_nil(strips) then
        return nil
    end
    for _, strip in ipairs(strips) do
        if strip.id == c.track then
            return strip
        end
    end
    return nil
end

-- The mixer page's four tracks follow the selection, four at a time.
local function follow_selection()
    if is_nil(grid) then
        track_offset = 0
        return
    end
    if not is_nil(selection) and not is_nil(selection.track) then
        for index, c in ipairs(grid.tracks) do
            if c.track == selection.track then
                local i = index - 1
                if i < track_offset or i >= track_offset + TRACKS then
                    track_offset = math.floor(i / TRACKS) * TRACKS
                end
                break
            end
        end
    end
    track_offset = clamp(track_offset, 0, math.max(0, #grid.tracks - 1))
end

-- The device --------------------------------------------------------------------------------

local function device()
    if is_nil(selection) or is_nil(selection.device) then
        return nil
    end
    return selection.device
end

local function dials()
    local d = device()
    if d == nil or is_nil(d.params) then
        return {}
    end
    local list = {}
    if not is_nil(d.dials) and #d.dials > 0 then
        local by_id = {}
        for _, param in ipairs(d.params) do
            by_id[tostring(param.id)] = param
        end
        for _, id in ipairs(d.dials) do
            if by_id[tostring(id)] ~= nil then
                list[#list + 1] = by_id[tostring(id)]
            end
        end
        return list
    end
    for _, param in ipairs(d.params) do
        local dial
        if not is_nil(param.kind) then
            dial = param.kind == "continuous" or param.kind == "integer"
        else
            dial = type(param.min) == "number" and type(param.max) == "number"
        end
        if dial then
            list[#list + 1] = param
        end
    end
    return list
end

local function last_bank(list)
    if #list == 0 then
        return 0
    end
    return math.floor((#list - 1) / ELEMENTS)
end

local function sync_bank()
    local d = device()
    local key = nil
    if d ~= nil then
        key = tostring(selection.track) .. ":" .. tostring(d.path) .. "#" .. tostring(d.device_id)
    end
    if key ~= bank_device then
        bank_device = key
        bank = 0
    end
    bank = clamp(bank, 0, last_bank(dials()))
end

local function param_position(param)
    if type(param.normalized) == "number" then
        return clamp(param.normalized, 0, 1)
    end
    if type(param.min) == "number" and type(param.max) == "number" and type(param.value) == "number" and param.max > param.min then
        return clamp((param.value - param.min) / (param.max - param.min), 0, 1)
    end
    return 0
end

-- Levels as an encoder's 0-127: the volume from silence (-60 dB) to +6 dB and a send from
-- silence to 0 dB, as the APC40 MkII script scales its faders and rings.
local function volume_value(db)
    if type(db) ~= "number" or db <= -60 then
        return 0
    end
    return math.floor(clamp((db + 60) / 66, 0, 1) * 127 + 0.5)
end

local function send_value(db)
    if type(db) ~= "number" or db <= -60 then
        return 0
    end
    return math.floor(clamp((db + 60) / 60, 0, 1) * 127 + 0.5)
end

local function pan_value(pan)
    if type(pan) ~= "number" then
        return 64
    end
    return clamp(math.floor(pan * 63.5 + 64 + 0.5), 0, 127)
end

-- Feedback ----------------------------------------------------------------------------------

local function key_of(page, element)
    return page * ELEMENTS + element
end

local function reported(key, value)
    local list = recent[key]
    if list == nil then
        list = { n = 0 }
        recent[key] = list
    end
    list.n = list.n % 6 + 1
    list[list.n] = value
end

local function saw(key, value)
    local list = recent[key]
    if list == nil then
        return false
    end
    for i = 1, 6 do
        if list[i] == value then
            return true
        end
    end
    return false
end

-- Writes an encoder's value back: never while it turns, never a value it just reported (the
-- session's echo of the turn), and only when it changed.
local function feedback(page, element, value)
    local key = key_of(page, element)
    local left = turning[key] or 0
    if left > 0 then
        if left == 1 then
            recent[key] = nil
        end
        turning[key] = left - 1
        return
    end
    if values[key] == value or saw(key, value) then
        values[key] = value
        return
    end
    values[key] = value
    if out ~= nil then
        suhina.send(out, suhina.midi.cc(page, FIRST + element, value))
    end
end

local function refresh()
    follow_selection()
    sync_bank()
    local list = dials()
    for element = 0, ELEMENTS - 1 do
        local param = list[bank * ELEMENTS + element + 1]
        feedback(DEVICE_PAGE, element, param ~= nil and math.floor(param_position(param) * 127 + 0.5) or 0)
    end
    for track = 0, TRACKS - 1 do
        local strip = strip_of(track)
        local first, second = nil, nil
        if strip ~= nil and type(strip.sends) == "table" then
            first, second = strip.sends[1], strip.sends[2]
        end
        feedback(MIXER_PAGE, track, strip ~= nil and volume_value(strip.volume_db) or 0)
        feedback(MIXER_PAGE, 4 + track, strip ~= nil and pan_value(strip.pan) or 64)
        feedback(MIXER_PAGE, 8 + track, first ~= nil and send_value(first.level_db) or 0)
        feedback(MIXER_PAGE, 12 + track, second ~= nil and send_value(second.level_db) or 0)
    end
end

-- Turns and pushes --------------------------------------------------------------------------

local function turn(page, element, value)
    local key = key_of(page, element)
    if page == DEVICE_PAGE then
        local d = device()
        local param = dials()[bank * ELEMENTS + element + 1]
        if d == nil or param == nil or type(param.min) ~= "number" or type(param.max) ~= "number" then
            return
        end
        local args = { track = selection.track, device = d.path, param = tostring(param.id) }
        if type(param.normalized) == "number" then
            args.normalized = value / 127
        else
            local v = param.min + value / 127 * (param.max - param.min)
            if type(param.steps) == "number" and param.steps > 0 then
                local step = (param.max - param.min) / param.steps
                v = param.min + math.floor((v - param.min) / step + 0.5) * step
            end
            args.value = clamp(v, param.min, param.max)
        end
        suhina.command("device.setParam", args, ID .. " device " .. tostring(selection.track) .. ":" .. tostring(d.path) .. ":" .. tostring(param.id))
    elseif page == MIXER_PAGE then
        local track = element % TRACKS
        local row = element // TRACKS
        local strip = strip_of(track)
        if strip == nil then
            return
        end
        local id = strip.id
        if row == 0 then
            local db = "-inf"
            if value > 0 then
                db = math.floor((-60 + value / 127 * 66) * 10 + 0.5) / 10
            end
            suhina.command("track.setVolume", { tracks = { id }, db = db }, ID .. " volume " .. id)
        elseif row == 1 then
            suhina.command("track.setPan", { tracks = { id }, pan = clamp((value - 64) / 63.5, -1, 1) }, ID .. " pan " .. id)
        else
            local s = type(strip.sends) == "table" and strip.sends[row - 1] or nil
            if s == nil or is_nil(s["return"]) then
                return
            end
            local db = "-inf"
            if value > 0 then
                db = math.floor((-60 + value / 127 * 60) * 10 + 0.5) / 10
            end
            suhina.command("track.setSend", { track = id, ["return"] = s["return"], level = db }, ID .. " send " .. id .. ":" .. (row - 1))
        end
    else
        return
    end
    reported(key, value)
    values[key] = value
    turning[key] = SETTLE
end

local function select_by(delta)
    suhina.command(delta < 0 and "track.selectPrevious" or "track.selectNext")
end

local function push(page, element)
    if page == DEVICE_PAGE then
        -- The top row's pushes: the previous and next track, and the device on or off; the
        -- bottom row's: the previous and next device, and the previous and next bank.
        if element == 0 then
            select_by(-1)
        elseif element == 1 then
            select_by(1)
        elseif element == 3 then
            local d = device()
            if d ~= nil then
                suhina.command("device.setEnabled", { track = selection.track, device = d.path, enabled = d.enabled ~= true })
            end
        elseif element == 12 then
            suhina.command("device.selectPrevious")
        elseif element == 13 then
            suhina.command("device.selectNext")
        elseif element == 14 or element == 15 then
            bank = clamp(bank + (element == 14 and -1 or 1), 0, last_bank(dials()))
            refresh()
        end
    elseif page == MIXER_PAGE then
        local track = element % TRACKS
        local row = element // TRACKS
        local c = column(track)
        if c == nil then
            return
        end
        local strip = strip_of(track)
        local id = c.track
        if row == 0 then
            suhina.command("track.setMute", { tracks = { id }, mute = not (strip ~= nil and strip.mute == true) })
        elseif row == 1 then
            suhina.command("track.setSolo", { tracks = { id }, solo = not (strip ~= nil and strip.solo == true) })
        elseif row == 2 then
            suhina.command("track.setArm", { track = id, armed = not (strip ~= nil and strip.armed == true) })
        else
            suhina.command("track.select", { track = id })
        end
    end
end

-- Handlers ----------------------------------------------------------------------------------

suhina.on_port_message(function(bytes)
    local message = suhina.midi.parse(bytes)
    if message == nil then
        return
    end
    local page = message.channel
    if message.kind == "cc" then
        local element = message.controller - FIRST
        if element >= 0 and element < ELEMENTS then
            turn(page, element, message.value)
        end
    elseif message.kind == "note_on" and message.velocity > 0 then
        local element = message.note - FIRST
        if element >= 0 and element < ELEMENTS then
            push(page, element)
        end
    end
end)

suhina.on_state(function(token, value)
    local kind = kinds[token]
    if kind == "grid" then
        grid = value
    elseif kind == "strips" then
        strips = value
    elseif kind == "selection" then
        selection = value
    end
    refresh()
end)

suhina.on_ports(function(inputs, outputs)
    out = outputs[1]
    -- The module may hold values from before: send every one again.
    values, recent, turning = {}, {}, {}
    refresh()
end)

kinds[suhina.subscribe("project.launcher")] = "grid"
kinds[suhina.subscribe("project.tracks")] = "strips"
kinds[suhina.subscribe("project.selection")] = "selection"

-- The quit reset: every encoder of the two pages back to zero, so the lights go dark.
local quit_reset = {}
for _, page in ipairs({ DEVICE_PAGE, MIXER_PAGE }) do
    for element = 0, ELEMENTS - 1 do
        quit_reset[#quit_reset + 1] = suhina.midi.cc(page, FIRST + element, 0)
    end
end
suhina.quit_reset(quit_reset)
