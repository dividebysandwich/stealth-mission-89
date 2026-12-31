-- Stealth Mission 89: the game's own ground for its recordings.
-- Shows the elevation map of the theater a recording was flown in ("Theater=StealthMission89.<name>")
-- and hides the game's other maps, which lie on real places, from it and from all other recordings.
-- The game writes this file; changes made here are lost.

local Tacview = require("Tacview195")

local PREFIX = "StealthMission89."

local addOn = Tacview.AddOns.Current
addOn.SetTitle("Stealth Mission 89")
addOn.SetVersion("1.0.0")
addOn.SetAuthor("Stealth Mission 89")
addOn.SetNotes("Shows the game's terrain under recordings of Stealth Mission 89, and only under those.")

local terrain = Tacview.Terrain
local telemetry = Tacview.Telemetry

-- The map shown: false before the first look, "" for another game's recording.
local shown = false
-- Updates left in which it is set once more (Tacview's own switching comes after the change).
local again = 0

-- The recording's theater, "" if it is not one of ours.
local function theaterAt(time)
	for _, name in ipairs({ "StealthMission89Theater", "Theater" }) do
		local index = telemetry.GetGlobalTextPropertyIndex(name, false)
		if index ~= telemetry.InvalidPropertyIndex then
			local value = telemetry.GetTextSample(0, time, index)
			if value and string.sub(value, 1, #PREFIX) == PREFIX then
				return value
			end
		end
	end
	return ""
end

local function show(theater)
	for _, id in ipairs(terrain.GetElevationMapList() or {}) do
		if id == theater then
			terrain.ShowElevationMap(id)
		elseif string.sub(id, 1, #PREFIX) == PREFIX then
			terrain.HideElevationMap(id)
		end
	end
end

Tacview.Events.Update.RegisterListener(function(_, time)
	local theater = theaterAt(time)
	if theater ~= shown then
		shown = theater
		again = 2
	end
	if again > 0 then
		again = again - 1
		show(theater)
	end
end)
