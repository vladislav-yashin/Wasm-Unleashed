# Controls

**English** | [Русский](../ru/controls.md)

The keyboard defaults are the original's. Keys and gamepad controls can be changed in the game's own options
(Options → Controls), where "Default" on a device restores its layout. A gamepad works only through these
bindings. On a standard pad (Xbox, PlayStation, Switch Pro) a profile whose controls were never changed gets
the pad's layout by itself when the pad is connected; otherwise pick the pad in the device list and press
"Default". The pad's layout is a modern one — left stick steers, RT throttle and LT brake (both analogue), A
handbrake, B look back, X reset the car, Y camera, RB / LB shift up / down, Start pause, L3 horn, d-pad up
lights, d-pad left / right turn signals, d-pad down hazards, right stick looks left / right. Wheels and other
devices get the original's layout. In the menus the d-pad or left stick moves, A selects. The keyboard keeps
working beside a pad: an action bound to the pad still answers its default key, unless that key is bound to
another action.

On a standard pad the race's dialogs and the replay bar have their own keys, which act only while a dialog or
the bar is up (never while driving): d-pad / left stick picks, A answers, B goes back.

| Screen | Pad |
|---|---|
| pause menu and its quit question | d-pad picks, A answers, B continues (on the question: "no") |
| result pages, notices | A closes the page, as Space does; on a failed mission's summary Y is "race again" |
| replay save | A saves under the typed name, or under the first free "Replay1", "Replay2"…; B closes it |
| "overwrite?" question | d-pad picks, A answers, B is "no" |
| replay playback | A play / pause, d-pad right / left speed up / down, d-pad up the result pages again, d-pad down restart, X save the replay, B quit, Y camera |

## Browser and touch

The game runs in the browser canvas. The fullscreen button in the browser toolbar enters browser
fullscreen; click the canvas first if the keyboard does not respond. Gamepads are read through the browser's
Gamepad API and work after the first button press or stick movement. Wheel force feedback is unavailable in
the browser, and controller rumble works in Chrome, Edge and Safari 16.4+; Firefox does not expose gamepad
rumble yet. On a pad the engine does not buzz continuously: rough shoulders, verges and grass rumble, tyre
scrub and wheelspin are felt near the grip limit, locked front wheels pulse while braking, and a gear change
gives a short kick. `FF.RoadGripVolume` sets the strength of the tyre and ABS cues; `FF.EngineVolume` only affects a
wheel, since a pad gets the engine through its sound. **Exit** in the game's front end saves the progress, leaves browser fullscreen and returns
to the site's home page; a page cannot close its own tab. Quitting a race from its pause menu returns to
the game's front end.

On touch devices an on-screen panel provides the essential controls: left / right steering, throttle, brake,
handbrake, pause, camera and gear up / down. The panel is shown for coarse pointers and can be used together
with a connected gamepad.

On touch devices, large steering and pedal buttons support sliding between buttons
without lifting the finger. Lower HUD instruments move above these buttons.
Menus use a D-pad, OK and Back; tapping the game itself still works. The ☰ button
opens the save, language and fullscreen toolbar. Tap an active in-game text field
to open the OS keyboard. Original character and length restrictions still apply.

With a mouse the toolbar stays open in the top right corner in menus. During a race the
game HUD fills every corner, so the toolbar folds into a ☰ at the bottom centre, in the
strip the dials and the track map leave free; its panel opens upwards above the button.

## Driving

| Key | Action |
|---|---|
| ← → | steer |
| ↑ | throttle |
| ↓ | brake / reverse |
| Space | handbrake |
| A / Z | shift up / down |
| R | put the car back on the track |
| H | horn |
| L | headlights |
| W / E | left / right turn signal |
| T | hazard lights |
| Q | abort the race |

## View and HUD

| Key | Action |
|---|---|
| C | next camera |
| B | look back |
| Y / I / U | look left / right / forward |
| F2 / F3 / F4 | rotate the camera clockwise / stop / counter-clockwise |
| F5 | HUD on / off |
| F6 | rear-view mirror on / off |
| F7 | map on / off |
| F8 | HUD transparency |
| Tab | the map's kind: rotating, radar, fixed |
| keypad − / + | the map's zoom out / in |
| 1 | cycle the HUD (does nothing, as in the original) |
| F9 / F10 | music / sound effects |
| F11 | view distance (the next of the four steps; the race only) |
| F12 | the sky's cloud layers on / off (the race only) |
| Alt+P | screenshot: `Unleashed00.tga` … `Unleashed98.tga` in the saves folder |
| Esc | pause; in the pause menu the arrows pick and Enter answers (continue, race again, quit, photo mode) |
| F1 | hide / show the pause menu or a result page, to look at the scene behind it |

These keys are fixed, as in the original, which sets them at every race start: the controls screen's Pause row (P) is not read
in a race (Esc pauses), and the map is on Tab, not on 2. The other rows of the controls screen can be changed. On macOS the
system may keep F11 / F12 for itself (Show Desktop and the like): hold fn, or turn on "Use F1, F2, etc. keys as standard function keys".

At the end of a race **Space** closes the result pages one by one and leaves the last one.

## Photo mode

A free camera for a paused race or a replay. Enter it from the pause menu's **photo mode** item (on a pad:
d-pad to it, A), or with **K** in the pause menu or a replay. The race or the replay stands still while it is
up. It is not in the original game.

| Keyboard / mouse | Pad | Action |
|---|---|---|
| W A S D, Q / E | left stick, LT / RT | move, down / up |
| arrows, right mouse button | right stick | look |
| Z / X | LB / RB | roll |
| wheel, `-` / `=` | d-pad up / down | zoom |
| Shift / Ctrl | L3 | faster / slower |
| Enter, Space | A | save a picture; `6` picks its size (1x, 2x, 4x the window) |
| H | Y | the game's HUD |
| Tab, R | | the hint, reset the camera |
| K, Esc, P, Backspace | B | leave |

Pictures are saved as PNG downloads at the current canvas resolution. The browser may ask where to save the
file or put it in its downloads folder.

## Native window and full screen

The game starts in full screen: a borderless window over the whole display at the desktop's own resolution (the display's
mode is never switched; on macOS it is the system's own full screen, a Space of its own). **Alt+Enter** switches between full screen and a window, in the menus, in a race and during the
movies; on macOS the system's own full-screen control does the same (the green button, **Cmd+Ctrl+F**). The choice is
remembered for the next start (`display.json` in the saves folder, beside `enhancements.json`).

The race resolution picked in Options → Graphics is the size the 3D scene is drawn at, scaled to the window or the screen
(the HUD and the menus stay at their own sharpness); the window keeps its size. The
pick is remembered for the next start in the same `display.json`, as a size: on a display that does not list that size the
largest one that fits inside it is taken (else the smallest).

## Menus

Arrows move between rows and change values, **Enter** confirms, **Esc** goes back. The mouse works as in the
original.

### Race panel

In a race (also in a replay and in photo mode) **`** (the key left of 1) opens a small panel on the left edge of the window: the frames the game
drew and the frames the screen showed in the last second (`-` where the graphics API cannot tell: it can on macOS and with Vulkan drivers that
have `VK_GOOGLE_display_timing`; a hidden window shows 0), the present mode in effect (`fifo`, `mailbox`, `immediate`, `fifo-relaxed`) and the monitor's
refresh rate, the frame times with a graph of the last frames (one bar a frame, the newest on the right, marks at 60 and 30 fps, the top at 50 ms: green met 60 fps, orange 30 fps, red neither), the GPU time and the busiest passes, the draw calls and triangles, the render and window size, the graphics card, the game tick and
its rate (64 a second), the speed, lap, track and car, and below them the rows of the enhancements tab. The race goes on while it is open and
the driving keys keep working. The panel is closed at the start of every race and is not available in the menus.

| Key | Action |
|---|---|
| ` | open / close the panel |
| [ and ] | the row up / down (the list scrolls) |
| , and . | the selected row one level down / up; the change takes effect at once and is saved, exactly as in the tab |

The keys are the physical ones, so they work on any keyboard layout. While the panel is open, `[ ] , .` belong to it; closed, only the backquote is
taken (also if a control of the game is bound to it). A value the card cannot give shows a dash (for instance the GPU time on a card without timestamp
queries). A row that needs another one (the car light needs the body clear coat) is greyed and starred while the other is off. A press of **0**
while the panel is open shows the original's look as everywhere (the panel then shows that look; changing a row ends it).

Every press of **0** (the digit key above the letters), in a race and in the menus, shows for two seconds *enhancements on* or *enhancements off* near the top of the window: what
the press did. If every row is already at the original's setting there is nothing to compare, and the message says so.
