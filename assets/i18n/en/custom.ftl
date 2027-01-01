# Custom missions: the main menu's CUSTOM MISSION, the list of the player's missions and the
# mission editor (src/custom_mission/), and the briefing of a custom mission
# (crates/stealth-mission/src/custom.rs).

## Main menu

menu-custom-mission = CUSTOM MISSION
    .facts =
        Missions you build yourself in the mission editor
        Place units, set their routes, choose the targets
        Save, export and import them as files

## The list

cust-list-note = YOUR MISSIONS
cust-none = No custom missions yet. Press NEW to build one.
cust-unnamed = (unnamed)
cust-row = { $theater } · { $date } { $time } · { $units } units
cust-row-issues = { $count ->
    [one] 1 thing to fix before it can be flown
   *[other] { $count } things to fix before it can be flown
}
cust-unreadable = Could not be read: { $error }
cust-new = NEW
    .facts =
        A new mission in the editor
cust-edit = EDIT
    .facts =
        Opens the mission in the editor
cust-copy = COPY
    .facts =
        Saves a copy of the mission under a new name
cust-delete = DELETE
    .facts =
        Deletes the mission (asks first)
cust-delete-confirm = REALLY DELETE
cust-export = EXPORT
    .facts =
        Writes the mission to a JSON file to share
cust-import = IMPORT
    .facts =
        Reads a mission from a JSON file
        On the desktop: from the exports folder, or drop a file on the window
cust-fly = FLY
    .facts =
        Flies the mission
    .issues = Fix what the editor lists first
cust-exported = Exported to { $path }
cust-downloaded = Exported: the browser saves the file
cust-copied = Copied to the clipboard
cust-import-none = No JSON files to import in { $path }
cust-import-pick = Pick a file to import:
cust-paste = Paste the mission's JSON:
cust-imported = Imported "{ $name }"
cust-import-failed = Could not import: { $error }

## The editor

cust-editor = MISSION EDITOR
cust-unsaved = NOT SAVED
cust-name = Name
    .hint = Name of the mission
cust-save = SAVE
    .facts =
        Saves the mission in your missions
    .unnamed = Give the mission a name first
cust-saved = Saved
cust-leave-unsaved = The mission has changes that are not saved.
cust-leave = LEAVE WITHOUT SAVING
cust-theater-clears = Another theater or era takes away the units, the airfields' sides and the targets.
cust-change-theater = CHANGE
cust-page-mission = MISSION
cust-page-units = UNITS
cust-date = Date
cust-year = Y
cust-month = M
cust-day = D
cust-defences = Theater defences
    .switch = THEATER DEFENCES
    .facts =
        The theater's own SAM sites and the guns round the enemy's places
        Each site on the side of its nearest airfield
cust-briefing = Briefing
    .hint = What the pilot is told before the flight
cust-help-mission = Set the theater, the date and the weather here, then place the units on the UNITS page. Click an airfield on the map to set its side.
cust-blue = BLUE
cust-red = RED
cust-cat-player = Your aircraft
cust-cat-aircraft = Aircraft
cust-cat-helicopters = Helicopters
cust-cat-air-defence = Air defence
cust-cat-armour = Armour
cust-cat-ships = Ships
cust-cat-structures = Buildings
cust-player-placed = Your aircraft is placed already: a second one has to go.
cust-other-side-types = The other side's types:
cust-battery = { $system } battery
cust-red-sam-sites = A battery placed from this list stands anywhere, its launchers round its radar. The theater's own SAM sites can be switched on too: click one on the map.
cust-help-place = Click on the map to place it.
cust-help-units = Pick a unit, then click on the map to place it.
cust-in-water = This stands in the water: it belongs on land.
cust-ship-aground = This ship or part of its route is on land: ships need water under them.
cust-help-route = Click on the map to add waypoints. ESC when done.
cust-help-pick = Click the target on the map.
cust-help-select = Click a unit, an airfield, a SAM site or a place on the map. Drag units and waypoints to move them.
cust-nothing-selected = Nothing selected
cust-primary = PRIMARY
cust-secondary-optional = SECONDARY (OPTIONAL)
cust-defend = DEFEND
    .facts =
        It is to survive instead of being destroyed
        Done after these minutes, or once its attackers are gone
cust-defend-row = Defend: { $target } ({ $minutes } min)
cust-target = Target
cust-owner = Side
cust-sam-site = SAM site
cust-place = Place
cust-sam-radar = SAM system
cust-site-off = Off
cust-site-theater = The theater's
cust-site-help = An enemy site of this system stands here when the mission starts.
cust-player-unit = Your aircraft
cust-side = Side
cust-type = Type
cust-waiting-soldier = Soldier animation
cust-soldier-lookout = 1. Scanning the horizon
cust-soldier-kneeling = 2. Kneeling and waving
cust-soldier-waving = 3. Standing and waving
cust-cat-rescue = Rescue
cust-soldier = Waiting soldier
cust-soldier-placed = The soldier is placed: a mission has one.
cust-soldier-help = A friendly soldier to pick up: land a helicopter within 40 m of him and hold still for 10 seconds.
cust-soldier-only-target = His pickup is the only objective of the mission.
cust-issue-two-soldiers = only one soldier can wait for pickup
cust-issue-soldier-target = the soldier must be the only objective
cust-issue-soldier-settings = delete the soldier and place him again
cust-issue-soldier-helicopter = the soldier needs a helicopter to pick him up
cust-aircraft = Aircraft
cust-count = aircraft
cust-wingmen = wingmen
cust-vehicles = vehicles
cust-start = Start
cust-start-air = IN THE AIR
cust-start-ground = AIRFIELD
cust-start-carrier = CARRIER
cust-starts-at = Starts at { $base }
cust-snap-other = No base of its side there: it starts at the other side's.
cust-snap-none = No such base in the theater: it starts in the air.
cust-heading = Heading
cust-delay = Starts after
cust-route = Route
cust-add-waypoints = ADD WAYPOINTS
    .facts =
        Then click on the map to add waypoints
        Drag waypoints to move them, right click takes one away
cust-adding-waypoints = DONE ADDING
cust-loop = LOOP
    .facts =
        After its last waypoint it flies (drives) the route again
cust-action-continue = Continue
cust-action-attack = Attack
cust-action-cap = CAP
cust-action-armed-recon = Armed recon
cust-action-sead = SEAD
cust-action-hold = Hold
cust-action-land = Land
cust-remove-waypoint = Remove the waypoint
cust-no-target = No target yet
cust-pick = PICK
cust-lands-at = Lands at { $base }
cust-altitude = Altitude
cust-delete-unit = DELETE UNIT
cust-ready = Ready to fly.
cust-issues = To fix:
cust-issue-no-player = place your aircraft (UNITS, Your aircraft)
cust-issue-two-players = only one aircraft can be yours
cust-issue-no-primary = choose a primary target
cust-issue-missing-target = a target is gone
cust-issue-no-base = { $unit } has no base to start from
cust-issue-enemy-base = { $unit } starts at the other side's base
cust-issue-player-loop = your route cannot loop
cust-issue-theater = unknown theater
cust-zoom-in = Zoom in
cust-zoom-out = Zoom out
cust-zoom-fit = The whole theater

## The briefing

cust-briefing-title = Custom Mission
cust-briefing-none = None
cust-briefing-primary = Destroy: { $targets }
cust-briefing-secondary = Secondary: { $targets }
cust-briefing-defend = Defend: { $targets }

## Combat air patrol, intercept and close air support missions (crates/stealth-mission/src/scenario.rs)

scen-cap = Enemy strike aircraft are expected over { $place }. Hold the air over it until they are beaten off: a single one that gets through can put it out of action.
scen-intercept = Early warning reports { $aircraft } on their way to { $place }. Shoot them down before they get there.
scen-escorted = Fighters escort them.
scen-cas-column = An enemy column of { $count } armoured vehicles is on the move near { $place }. Find it and destroy it.
scen-cas-group = { $count } enemy armoured vehicles have gathered around { $place }. Destroy them before they move on.
scen-armour = { $count } armoured vehicles near { $place }
