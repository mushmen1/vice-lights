# Changelog

## Unofficial variant v108, based on 0.9.35

Everything that is different from the original. Made for GTA VI build 1.0.2.1, on Darner with VISE.

### New

**Keyboard and mouse**
- The keyboard and the mouse are places of their own for every effect, beside the other lights of the PC.

**Police**
- The wanted stars on F1 to F6, as the game draws them: grey, white or red, hollow or flashing. The red ones, for an area the police still watch, have a switch of their own.
- "Busted": two seconds of fast red and blue in four blocks, then all stands still, bars close over it, and it goes over into a cold blue. No green wave after an arrest.

**Radio**
- On a keyboard every radio station of the wheel has a picture of its own. It fills all the keys. It follows all of the music, the bass, the middle and the treble, or the voices on the two stations where people talk: a wall of flames on V-Rock, palms before a low sun on Vice City FM, a skull whose eyes burn with the drums on The Chamber 106.6, a skyline of neon on VCRR, and so on. WKTT is the flag of the USA, and its stars go with the voice. A glass of beer fills up before the flag on the radio of the Mud Club.
- On the mouse, the other lights of the PC and the lamps every station has the main colours of its picture, two to six of them, and a way to move of its own. A keyboard shows them only in "No-flash mode", and plain with "PC animations" switched off. The mouse shows the flag for WKTT as well.
- Each lamp of a room has one of these colours and goes on to the next every twelve seconds, so two lamps show all of them in turn. Several lamps at one place have a colour each.
- Each of the five podcasts has a picture that goes with the voices: a crown (Drunk Kings), a heart, a ring and a knife (F*ck, Marry, Murder), an old film (Vice City True Stories), three figures (Final Act) and the doors of a shelter that are shut when the episode is over (The Safe Trap). The Sniper of La Perle has painted panels. As long as the game does not say what plays, a microphone shows.
- A new song sends one soft wave from the middle to both edges of the keyboard and the mouse, in the colours of the station. Not for anything shorter than a minute, and not in "No-flash mode".
- F7 to F12 fill up while a song or an episode plays, in the colours of the station. Not for anything shorter than a minute either.
- The pictures and the colours move with the station's own sound, or at a fixed rhythm.
- Also in headphones on foot, and not while the radio of the vehicle is off.
- How the stations move and how bright they are can be set: for all with music, for all with talk, and for each station by itself. Bass, voices, treble, background noise, reaction, speed and brightness, on the settings page and on a page "Stations" of the menu in the game.
- The strength of the wave can be set, 0 for none, and the song on F7 to F12 switched off.
- "Audio source": music only, which is the radio of the game or the music of the club without engines, shots, voices and other programs, or all sounds of the PC.
- "Balanced radio equalizer": the mids and the treble reach the top as well. Off, the bass leads.

**Music and clubs**
- Each light shows what you choose while the radio plays: the station, its colours without any movement, the music as bars or brightness, or nothing. On the settings page and on a page "Music" of the menu in the game.
- Six clubs are known: NINE1NINE, The Vault, Jack of Hearts, Delights Cabaret, The Rusty Anchor and VYB, with places of their own for the equalizer.
- With "Music only" the lights follow the music of the club itself. The game gives every club a hidden station, and the mod takes the sound of that one: no engines, shots or voices, no other club next door, and no other program of the PC.
- In The Vault each floor has its music. Upstairs the cheers of the crowd and the smoke machines come under the same number as the music; the lights stay with the music.
- The terrace of NINE1NINE belongs to the club, though it is outdoors for the game. The recording studio over the Jack of Hearts has its own song. In The Rusty Anchor the lights go on with the jukebox.
- When a song goes over into the next the lights follow the louder one.
- When a club's own music stays silent for three seconds, the lights follow the mix that plays in its place.
- Every club has effects of its own, five for each of nine places: NINE1NINE and its terrace, both floors of The Vault, Jack of Hearts and its studio, Delights Cabaret, The Rusty Anchor and VYB. The bass, the mids and the treble each have a part, on the keyboard, the mouse and the other lights of the PC. The equalizer stays as a choice.
- "Room lamps in clubs": six ways for the lamps to follow the music, for any number of lamps. All alike in the colour of the loudest part, shared out, ping-pong, blended, round the room, or the original equalizer.
- "Brightness in clubs": one for each of the keyboard, the mouse, the other PC lights, the ceiling, the sides and the floor. It changes nothing outside the clubs, and alerts keep theirs.
- "Balanced club equalizer": the mids and the treble reach the top as well. Off, the bass leads.
- "Set as club", on the page "Clubs" of the menu in the game: go into a bar the mod does not know and switch it on, and the lights follow the music there from then on.
- "Music gain", 50 to 200 percent: how strongly the lights follow the music, for the equalizer and the effects of the clubs.

**Thresholds**
- Three can be set under their effects, on the settings page and in the menu: the health below which the red heartbeat starts (10 to 60 %), the speed at which the speedometer is full (80 to 400 km/h), and the condition of the engine below which its light shows (10 to 100 %).

**OpenRGB**
- "Pause the effects of OpenRGB": with an effect of its Effects Plugin running, both write to the same lights and they flicker. The effects stop when the game or the settings program opens, and play again when it ends, also after a crash. A list of effects that is not saved is left alone, and a line says what to do.

**Language and menu**
- French, on the settings page and in the menu in the game.
- Options in the menu can be clicked, and so can the bars for brightness and gain.
- The names and the descriptions of the settings are written anew in English, German and French: what each one changes, and which lights it affects.

### Changed

- While the game is paused or its map is open the lights show "normal", which is what shows when nothing happens. Before, the lamps of the room went back to how they were.
- A star that flashes on the screen before there is a chase flashes on F1 as well. The rest of the lights wait for the chase.
- Someone who installs this variant for the first time sees the station on the keyboard and the mouse, and the music on the other lights. Settings from before stay as they are.
- The lights dance indoors only in the six clubs and in places added as a club. Before, any steady bass indoors would do, also at home.
- "Music only" never listens to the whole PC in its place. If the sound of the game cannot be read, for example after an update of the game, the lights do not follow it, and the settings page and RadioCapture.log say so. Places added with "Set as club" are the exception: their music is not known, so all sounds count there.
- The lowest row of the keyboard keeps the colour of the rest while the speedometer is not full. It was black.
- At night the light indoors goes over "Neon nights". The neon stays outside.
- The police lights and the green wave go by the stars on the screen, which end sooner than the game's own count.
- The stations have a brightness of their own. "Ambient brightness" no longer changes it. What was set there before is taken over for them once.
- "The lights show now" in the menu names the station, the music or the light indoors.
- The menu shows the version of this variant.

### Fixed

- The lamps of the room come back as they were when the game or the settings program ends, with their colour or scene and their brightness. They were remembered again while they still faded back, so half way, and what a busy Hue bridge refused was lost. Lamps of other makers at a Hue bridge get their colour and brightness at once and without fading. Moving scenes and effects of Hue play again.
- "Engine damage" stays away from an engine in good condition. In this game its condition goes from 1 to 0 and was read as if it went from 1000, so every engine was taken for one at its end.
- "Money" plays only for a gain, not after loading or a change of character.
- The settings page fits a small window.
- A controller with many sockets, such as a Nollie with 16 or 32, no longer makes the settings page wider than the window: at most eight sockets stand in a line.
- The lights know at once that you get into a vehicle or out of it. With VISE it took up to half a minute: the mod waited for ViceHook to say so, and the ViceHook.dll that comes with VISE never does. The game itself is asked now, for the stars as well.
- A station shows once the radio of the vehicle plays, not when it is only switched on. In a parked car it can be switched on already while nothing is to be heard, and the lights showed its station. The engine does not matter: with the radio playing and the engine off, the station stays. That a radio has a state of its own beside its switch was found by [c4k3ss](https://github.com/c4k3ss/GTA-VI-Spotify-Radio).
- With "Music only" a station also waits until its sound comes.
- In the first vehicle of a game, with its radio off, a station showed after 20 seconds without a sound. It stays away now.

### Log files

- StarStates.log, RadioStations.log, RadioCapture.log, ClubMusic.log and Lamps.log beside the mod help to find mistakes. They stay on your PC, and "Write logs" on the settings page switches them off.
- RadioStations.log notes the stations, whether the radio is switched on and whether it plays, every song by its number and whether a wave went for it, and how long the lights take after you get into a vehicle.
- RadioCapture.log has the time of day, and ends after 5000 lines. About clubs it notes something only indoors, or when something changes.
- ClubMusic.log is about the six clubs only: the room, the height, which stations the game decodes there and how loud they are. No sound is recorded.
- Lamps.log notes how each lamp of the room was before, what was sent to bring it back, and whether it came.

### Tested

Devices: Razer Huntsman Elite keyboard and Razer Basilisk V3 mouse through Razer Chroma, and PC lights on a Nollie 16CH, as part of a group in OpenRGB. In the room two Tuya bulbs at a Philips Hue bridge.

- **Seen in the game** (v41 to v48): 21 radio stations with the two colours each had then, not with the pictures yet, headphones, the five clubs, the stars on F1 to F6 with one and two stars, "Busted", the green wave, "Money" and the change of character.
- **Seen in the game** (v61): the song on F7 to F12, the doors of The Safe Trap up to the alarm at the end, and the bars of the menu that can be clicked. On the settings page, the 16 sockets of a real Nollie 16CH.
- **Seen in the game** (v65): a parked car with its radio switched on, where the lights waited nearly five seconds until it played, three minutes of radio with the engine off, the radio going out with the engine, about twenty changes of station, and the wave at a new song, after three advertisements that sent none. v66 has the same code for this, without the measurements that were in the log for it.
- **Seen in the game** (v66): the light indoors over "Neon nights", and "Set as club".
- **Seen in the game** (v83 to v89): the music of NINE1NINE with its terrace, The Vault on both floors, Jack of Hearts with its studio, Delights Cabaret and The Rusty Anchor with its jukebox; the equalizer with the radio, balanced and not; and a vehicle with its radio off. By the log 23 stations, each shown a tenth or two of a second after the change.
- **Seen in the game** (v93 to v108): the effects of NINE1NINE with its terrace, The Vault, Jack of Hearts with its studio, Delights Cabaret and The Rusty Anchor, on the keyboard, the mouse and the PC; another effect chosen, all six ways for the lamps, the brightness in clubs, the equalizer in clubs balanced and not, and the police in a club. The stars, the green wave, "Busted" and "Wasted", shots, hits and explosions, low health, "Money", the change of character, the big jump, day and night, neon, water, rain and lightning. The stations with and without movement, and the radio switched off. The effects of OpenRGB 1.0rc1 that stop and come back. The two bulbs that come back to their scene at their brightness. Pause and map. The three thresholds.
- **By the log of the game** (v58 to v61): the pictures of 23 stations, all of the wheel but the Mud Club, and of the five podcasts were switched on in turn, and the sound of all of them comes through. The game says how much of a song is left. The lights follow a tenth of a second or two after the radio is on or the station changes.
- **Only in automatic tests so far:** VYB, a room with more than two lamps, the pictures of the Mud Club and The Sniper of La Perle, the first start, and the mix that stands in when a club's own music is silent.

### Known gaps

- VYB is only there during a mission, and was not tried.
- The song of the studio was found by what else plays there: its station has no name that is known.
- What plays for less than a minute counts as an advertisement or a jingle, and longer ones as a song: the game does not say which it is.
- Whether the radio plays is read from the game's memory as well. Where that fails, its switch counts.
- The podcasts, the wave and F7 to F12 need the game's answer about what plays. Through VISE it comes. Without it a podcast shows the microphone, and the wave and F7 to F12 stay away.
- Worldwide FM plays one mix of two hours. F7 to F12 show how far that is, and no wave comes between its songs.
- The podcasts are known by the sounds of build 1.0.2.1. Anything else in the media player shows as The Sniper of La Perle.
- The Mud Club is in the open, so the music there is not followed on foot. Its station has a picture like the others. "Set as club" does not help there: it needs an interior.
- The stars, "Busted", the sound of the radio and of the clubs and the list of stations in the log read the memory of the game, at places that hold for build 1.0.2.1 only.
- "Music only" is the one thing that also writes into the memory of the running game: one address, so that the sound of the radio and of the clubs passes through the mod, which copies it. The sound itself and the files of the game stay as they are. Nothing is written as long as "All PC sounds" is chosen.

## 0.9.35

- "Cash" in Home Assistant shows the money you carry. It was always 20000 ([#9](https://github.com/corgan2222/vice-lights/issues/9)).
- The effect "Money" now comes when your wallet grows. It read the same wrong number and missed it.
- ViceLights.exe finds Vodka Continued by itself and keeps the mod there up to date.

## 0.9.34

- New: with PS Export Bridge 0.11.0 or newer your PC is a device of its own in Home Assistant, and the dashboard cards made for the PS5 show it as they are: choose "PC" as the device. For that the mod also sends the frame rate, the processor's load, the free space, the names of processor and graphics card and how long the PC has been on, and with an NVIDIA card its temperature, clock, power and fan. As before only to your own Home Assistant, and only after your yes.

## 0.9.33

- New: your game's values in Home Assistant, through the integration PS Export Bridge 0.10.0 or newer: progress on the 100 % list, play time and money, and while you play wanted level, health, speed, weather and more. After the sign-in the mod looks whether the integration is there and asks once. Without a yes nothing is sent. If you also play on a PS5, both fill the same sensors. The switch is on the page "Room".
- New effects: "Engine damage", "In the air" and "Big jump", each with its own switch, places and strength.
- While the pause menu is open the lamps go back to how they were.
- Disconnecting the Hue bridge or signing out of Home Assistant while the lamps play gives them back first. They used to keep the colour of the effect.
- Lamps of a bridge that is no longer connected do not hold up the end of the game any more: closed programs start again about 6 seconds sooner.
- The mod notes the moment the game's window closes at once, so the next start can tell in the log how the last game ended.

## 0.9.32

- The mod does everything on its own now. "Open settings" on the menu's page "About" opens the settings in the browser, served by the mod itself at 127.0.0.1:47823, for this PC only and only while the game runs. ViceLights.exe is an extra: it installs the mod, plays the effects without the game, and puts the lamps back even after a crash.
- When the game's window closes, the mod puts lamps, PC lights and closed programs back itself. What it could not finish, it does at the next start. The next start also says in the log how long that took.
- An installed OpenRGB is found and started by itself when it is switched on in the settings.
- Tour, tests and "Find a device" work from the page while the game runs. A test ends 15 seconds after the page is closed.
- Settings that the mod and the program save at the same time no longer overwrite each other, and a file that is damaged or only half written never replaces the good one: it is put aside.
- "Update" no longer reports an error because of a file that is in use but has not changed.
- "Disconnect" was not translated in the English page.
- The files no longer contain folder names of the computer they were built on.

## 0.9.31

- New, experimental: Razer keyboards, mice, mousepads, headsets, keypads and Chroma Link through Razer Synapse, which stays open. The switch "Razer Chroma" is on the page "PC lights" and is off by default. Synapse does not say which devices are connected, so all kinds are listed.
- With Razer Chroma on, Razer devices that OpenRGB finds as well are left to it, and Synapse is no longer among the programs to close.

## 0.9.30

- Wind and snow join the rain, under the same switch: gusts pass over the lights in a storm, snow brings pale light and flakes. The rain itself is as it was.
- New: "Shots", a short pale flash when you shoot, and "Explosions", a ball of fire when something explodes nearby. Each has its own switch, places and strength. Single shots flash one by one, rapid fire is one steady light instead of flicker. They cover everything else: police lights and heartbeat rest while you shoot.
- When the picture fades to black, every light goes out, and comes back with it.
- New: "Character switch". Teal and pink circle around each other, then Jason's teal or Lucia's pink rises through the room.
- With ViceHook 0.12 or newer the stars, getting in and out of a vehicle, death and a new figure of the player come as its events instead of being asked for. The slow question who the player is comes only when that changed.
- The player's figure is looked up anew after a loading screen and while it seems dead. The one of the loading screen was kept, and the lights could stay red.
- After a change of character the health of the old one was read for up to half a minute.
- The page "About" says "Version" above the version.
- Loaded by ViceHook instead of VISE, the menu had white bars across the whole screen where its key pictures are.

## 0.9.29

- The camera stands still while the menu is open: the game gets no mouse at all then, not even the raw data some runners turn the camera by, and the right stick rests as well.
- The menu shows what to press as pictures: the buttons of a PlayStation or an Xbox controller, keys, or the mouse, whichever was used last.

## 0.9.28

- The mouse really works in the menu: with Windows scaled, its first move sent the pointer into a corner.
- The menu no longer opens and closes over and over: its key is taken from ViceHook's key events alone.
- Esc and the circle (B) close the menu, from everywhere in it. The triangle (Y) or T tries the chosen effect out, as "Test" in ViceLights.exe does; once more, or closing the menu, ends it.

## 0.9.27

- The mouse works in the menu: pointing chooses a line, a page or a place, a left click switches, the wheel goes up and down, a right click closes. It is read by the mod itself: with Windows scaled, the pointer ViceHook tells jumped into a corner.
- Equalizer and ambilight stand at the top of the menu's first page, now called "Mode + light"; the page "Sound + screen" is gone.
- Every message on the screen names the key of the menu.
- The menu's own key closes it, too.

## 0.9.26

- When the game has started, a message names the key of the menu. With ViceHook loaded, this and the other messages show in its corner of the screen, as those of other mods do.

## 0.9.25

- The menu's key is the only key in the game. Pause, ambilight and equalizer have no keys of their own any more: the menu switches them ("Lights on" for the pause).
- A controller no longer opens the menu unless that is chosen in ViceLights.exe: mods that turn the keyboard into a controller opened it by accident.

## 0.9.24

- Where an effect plays can be set in the menu in the game: right on an effect that is on goes over to PC, ceiling, lamps and floor, Enter switches one, left goes back.
- The keys are watched on a thread of their own. Asking Windows for a key took up to 62 ms in the game, and the game stood still for as long.

## 0.9.23

- The keys in the game work every time: the menu's, pause, ambilight and equalizer each worked only once until the game was started again, because their release was never noted.

## 0.9.22

- `ViceLights.exe --update` brings the plugin up to date in every runner that has it; the build does that itself.

## 0.9.21

- The menu opens again after it was closed: a controller button whose release never arrived stayed down for good, and the two buttons that open the menu could not go down a second time.
- Enter during a benchmark no longer begins it anew.

## 0.9.20

- The benchmark on the menu's Debug page runs by itself for a minute, in three parts: every call into the game in every frame, then all but PLAYER_PED_ID, then none. It keeps the times of the frames and of each call, what ViceHook counts for each of its plugins, and whether another way to the player's figure gives the same one. ViceHook runs its plugins' scripts from its own hook on PLAYER_PED_ID, so that call seemed slow.

## 0.9.19

- The menu has a Debug page. While it is open, every call the lights make into the game is measured in every frame and shown with its times, as are the times between the game's frames. Enter measures for 20 seconds and keeps the result with the mods that were loaded; ViceLights.exe lists these measurements under More and shows which mods differ from one to the next.

## 0.9.18

- While the menu is open the game no longer acts on the buttons that work it: no phone, no weapon wheel, no cover. Walking and driving stay.
- Who the player is, is asked twice a minute: that one call into the game took up to 27 ms.

## 0.9.17

- Who the player is, is asked every four seconds and no longer many times a second: that call into the game is slow on some runners.

## 0.9.16

- The player's health, stars and handle are read in ticks of their own, and a slow tick names the call into the game that took longest.

## 0.9.15

- A short word in the game tells when the lights turn to the music (Equalizer), to the screen (Ambilight) or back to the game's world. It can be switched off in the menu and in ViceLights.exe.
- Programs the mod starts are opened through Windows' own shell, as if you had opened them yourself. A launcher that waits for everything the game started no longer shows the game as running after it has closed.
- The words on the game's screen are German on a German system.

## 0.9.14

- The game no longer stutters because of the lights: its values are read a few at a time, not all at once. Every call into the game is costly on some runners.
- While the menu is closed, controller and mouse are asked far less often.

## 0.9.13

- Programs the mod starts from inside the game (OpenRGB, iCUE, the helper that waits for the end of the game) are started on their own. A launcher took them for a part of the game and showed it as still running after it had closed.

## 0.9.12

- The menu in the game works with the mouse where ViceHook is loaded: the wheel chooses, a left click switches, a right click closes. From ViceHook 1.0 a pointer chooses lines and pages.
- The menu in the game works with a controller: both sticks pressed open it, the D-pad or the left stick chooses and changes, A switches, B closes. The buttons that open it can be chosen in ViceLights.exe.
- With ViceHook loaded, the menu takes keys and controller from it, and the game no longer gets them while the menu is open.
- Up and down also reach the row of the pages, where left and right turn them, so the arrows or the D-pad alone reach everything.
- The game no longer stutters now and then because of the lights: its thread waited for the lights' own thread.

## 0.9.11

- The plugin is installed once: in VISE's plugins folder, or in ViceHook's mods folder where there is no VISE. A second copy from an earlier version is taken out with the next update, so the game no longer loads it twice.

## 0.9.10

- A key with Alt, such as Alt+F1, can be set in ViceLights.exe: its window kept the press to itself.

## 0.9.9

- ViceLights.ini beside the plugin holds four lines for a mod manager: the menu's switch and its key, and the switches of the ambilight and the equalizer. The keys of ambilight and equalizer are set in ViceLights.exe.

## 0.9.8

- Keys can be combinations such as Alt+F1. In the settings a key is set by pressing it.
- The menu in the game can be switched off.
- ViceLights.ini beside the plugin now holds only the menu's switch and the keys of the menu, the ambilight and the equalizer, so a mod manager shows just these. All other settings are in ViceLights.exe and in the menu. An older ViceLights.ini is replaced.

## 0.9.7

- A menu in the game switches every effect and sets the brightness: End opens it, the arrow keys choose and change, Q and E turn the pages, Backspace closes it. Its look follows bwcon's HUD Meters. It needs a loader that can draw on its overlay.

## 0.9.6

- The ambilight can be tried out with moving pictures in place of the screen: an orbit and four coloured sides to check where the lamps sit, rainbow, sunset, neon, night drive, ocean, fire, and a show of them all. The settings show what the lights get to see.

## 0.9.5

- Other programs that drive lights (iCUE, ROCCAT Swarm, Razer Synapse, Logitech G HUB, SteelSeries GG, SignalRGB, NZXT CAM) are found while OpenRGB is used. With your consent, asked once for each, they are closed while the game or the settings window is open and started again after that.

## 0.9.4

- OpenRGB can be downloaded from the settings: the newest release from its own project, unpacked and started.
- iCUE is started when it is wanted, installed and does not run.
- The test of a device no longer lights another one when no PS5 controller is connected.
- iCUE and OpenRGB are not started again when the user closes them.

## 0.9.3

- OpenRGB.exe can be chosen in the settings. It is started in the tray with its SDK server on when it does not run.

## 0.9.2

- Testing a device of the PC turns all others dark. "All off" keeps them dark between the tests.

## 0.9.1

- Every device of the PC has a Test button: only that device shows a rainbow, and a white light runs along it.
- The number of lights OpenRGB asks for is taken over from iCUE with one click.
- A click is no longer lost while a test plays.

## 0.9.0

- Philips Hue without Home Assistant: the settings find the bridge, you press its button, and choose your lights.
- The room is reached through Home Assistant or through Hue, never both at once. Each keeps its own choice of lights.
- OpenRGB: controllers it knows no lights of are listed, and you enter how many are connected.
- OpenRGB started again, or with other devices, is noticed within seconds.
- With OpenRGB alone, the settings say so when iCUE still holds on to Corsair devices.

## 0.8.0

- You choose for each effect where it plays: PC, ceiling, lamps, floor. Your settings from before carry over.
- The PC's lights are used one by one: moving patterns for every effect, and colours as the eye sees them.
- Hits and lightning are clear to see: brighter, a little longer, and no lamp misses one.
- The PC's devices are listed by where they come from, and each can be switched off.
- Choose between iCUE, OpenRGB or both. A device both know is used only once.
- One Ambilight and one equalizer instead of three switches each.

## 0.7.0

- Every effect has a Test button that plays it over and over, and shows where it plays: PC, ceiling, lamps, floor.
- Shades and soft edges on the PC's lights instead of one full colour. Can be switched off.
- Three more brightness controls: the PC's lights, everything while nothing happens, and the ambilight.
- Keys in the game for the ambilight (Page Up) and the equalizer (Page Down). A short word on the screen says
  what was switched.
- The lights of the room can be switched off without signing out.
- The settings page says it plainly when only the PC's lights or only the room take part.

## 0.6.0

- Vice Lights is a native mod now: one plugin for VISE and ViceHook. Python is no longer needed on Windows.
- It lies in the runner's `plugins` folder, so mod managers can install it, and starts and ends with the game.
- `ViceLights.exe` is only for setting up: installing the mod, signing in to Home Assistant, choosing lights and
  trying the effects. It also puts the room's lights back when the game closes.
- The effects can be changed in `ViceLights.ini` too, also while you play.
- The pause key can be chosen. It is Pause now, because F4 opens ViceMenu.
- iCUE and OpenRGB are found when they are started later than the game.
- The sign-in for Home Assistant is kept encrypted for your Windows account.
- For now the native version is for Windows only. Linux keeps the Python version.

## 0.5.0

- The equalizer uses the shape of each device: a keyboard, memory and other devices with rows show bars that
  rise from the bottom, bass on the left and treble on the right. Strips and fans show the bands by brightness.
- With the ambilight a keyboard shows the whole picture of the screen.
- You choose which screen the ambilight reads.

## 0.4.0

- Ambilight: the lights show the colours at the edges of your main screen. Off by default, with one switch
  for the PC and one for the room. Windows only for now.
- The settings page shows live what every place in the room and every PC device is doing, with an icon in
  the light's colour. During the tour each scene says what it does.
- A picture of the room, seen from your chair: drag each light to where it is.
- "Try it now" plays a minute of the equalizer or the ambilight without the game.

## 0.3.0

- A PS5 controller's light bar and its five small lights join the PC's lights, on USB and Bluetooth.
  Rumble and triggers stay the game's. It has its own switch under PC lights.
- The equalizer has one switch for the PC and one for the room.

## 0.2.0

- Sound mode: while the radio plays in a vehicle or music with a steady bass plays indoors, the lights become
  a graphic equalizer. On by default, with its own switches.
- After signing in to Home Assistant you tick the lights the mod may use; no other light is listed or touched.
- A second package for Windows brings Python with it.
- The pause key is F4.
- The settings page no longer opens with a notice about flashing light; "No flashes" is under Effects.

## 0.1.0

First version as Vice Lights.

- One game script instead of two, with F4 to pause the lights.
- A settings page in the browser, in English and German.
- Room lights through Home Assistant: sign in on Home Assistant's own page, give each light its place in
  the room. The lights are put back when you stop playing.
- PC lights through iCUE and OpenRGB, found by themselves. RGB hardware that cannot be reached yet is named.
- Every effect has its own switch. "No flashes" for people who are sensitive to flashing light.
- One click installs the game script into VODKA and larp.
- Windows and Linux.
