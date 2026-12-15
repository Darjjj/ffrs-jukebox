# Changelog

## 1.9.1 - 2026-12-15

- Fixed the jukebox staying off with "This version of the game isn't supported yet" on PCs where the
  game takes a while to start. Its start-up check ran before the game had finished loading, so
  everything it looked for seemed missing. It now waits for the game to finish loading first.

## 1.9.0 - 2026-12-10

- Works with the December game update.
- Game updates no longer switch the jukebox off by themselves. At start-up it finds the parts of the
  game that an update moves, and checks everything it relies on against the game's own description of
  it. It runs whenever all of that matches, and stays off (saying so in the menu) only when something
  it uses really changed.

## 1.8.1 - 2026-11-10

- Fixed "Checking songs for missing audio" staying in the menu for good, and "Heard in game" not
  updating, for anyone who plays game songs from the moment the game starts. The check now knows
  this game version's songs already; "Check songs again" still runs it by hand.
- Your settings are safer against a power cut or a system crash: saves are written through to the
  disk, and if the settings file ever comes back empty or damaged, your settings are restored from
  a copy made at the last good start instead of going back to defaults.
- Your own music follows you when you switch Windows' sound device (speakers to a headset, say)
  instead of staying on the old one until the game restarts.
- A game song picked up after a battle or at the game's start that the game cuts off is started
  again where it was, instead of being skipped. A playlist that has played to its end (Repeat off)
  stays quiet at the next start, like Stop.
- "Play from" is now the **Everywhere** tab under Music for, so all the lists are chosen in one
  row. Nothing changes in how it plays; your settings carry over as they are.
- A lighter load on the game while it plays.
- The log of the session before is kept as `ffrs_jukebox.log.old`. The jukebox also works next to
  mods that hook the same game function, and says so plainly when one gets in its way.

## 1.8.0 - 2026-11-07

- New: a song that wouldn't play stays in your lists, greyed out, with why on hover. Click it to try it
  again. Play next on one gives it another try too.
- New: Move up and Move down in a song's + menu, for reordering Favorites and your playlists with a
  controller. The menu stays open and follows the song as you move it.
- The jukebox now runs only on the game build it was made for. On any other it leaves the game alone
  and its menu says it needs an update, instead of risking a crash. The impatient can set
  `allow_untested_build = true` in the settings file to run it anyway, at their own risk.
- Fixed a loud buzz when a looping game theme was picked up past the end of its audio, at game start or
  after a battle. Seeking, in game themes and in your own songs, is clean and keeps its place.
- Pausing holds in every case: as a song ends, when a song fails, during a crossfade, through a battle;
  and it silences anything still fading out.
- Your own music comes back by itself when the game's window reappears or the sound device changes,
  instead of playing on in silence with the game's music muted.
- Shuffle keeps its place when a list changes, and with Repeat off it ends once every song has had
  its turn. Play next keeps your place through a battle with its own battle music.
- Settings are safer: a settings file that's briefly locked, or has one wrong value in it, is no longer
  reset to defaults; a damaged file's backup is never overwritten; the last change and the song to
  resume are saved as the game closes.
- The silent song check runs only while exploring, so a loading map or a scene can't mark a song as
  having no audio, and it no longer interferes with the game's own music.
- Smoother all round: far less work each frame with a big music library, a lighter load on the game
  while it plays, crossfades matched to short songs, and no pile-ups on slow drives.
- Many smaller fixes in the menu: controller navigation, key rebinding, titles with accented letters or
  curly quotes, folder pages, sliders, and the key reminder.

## 1.7.1 - 2026-11-06

- Your own songs now pick up where they left off after a battle and when the game starts, like the
  game's songs already did.
- New: the full menu shows the game's own song you heard last, with a star to add it to Favorites.
- New: "Play next" on a song's + menu lines it up to play after the current song, then your list
  carries on where it was. It waits out a battle, and the full menu shows it with a way to take it off.
- New: "Game themes" under Play from and Music for plays the game's full-length songs, leaving out
  its short jingles and stingers.
- "All songs" chosen under Music for is honored instead of falling back to "Play from".
- Pausing sticks: a battle ending, a retry or a seek no longer starts a paused song again.
- Rescanning the music folder happens in the background and keeps every song straight, even when
  files are added or removed mid-battle or while the song check runs.
- With no sound device at start-up, your own music comes back once one is connected, instead of
  needing a restart; songs are no longer skipped as broken because of it.
- Your own music stops the moment the game window closes, instead of playing on for a second.
- Lighter background work on the game thread while a save loads and while a song plays.
- Your own songs open, and jump to where they left off, in the background, so starting one no
  longer costs the game a frame. The full menu does less work while it's open, and the jukebox's
  start-up search for the game's sound system is spread out instead of done in one go.
- A big music folder no longer delays the overlay at start-up, which could bring back the start-up
  buzz.
- After a game update the jukebox switches itself off and says so in the menu, instead of risking a
  crash.
- Clicking a song while the music folder is being rescanned plays that song, not its neighbour.
- Short songs play properly with a long crossfade, and a paused song stays paused near its end.
- Pausing, or a cutscene starting, also silences a song that was still fading out.
- The song check no longer marks a game song as having no audio when the game just wouldn't start
  it during a load.
- A trigger bound to a jukebox action no longer reaches the game too.
- A settings file saved in another encoding is kept aside as `ffrs_jukebox.toml.bad` instead of
  being lost.

## 1.7.0 - 2026-11-05

- Performance: settings are saved on a thread of their own instead of the game thread, controller
  slots are checked across frames instead of all at once (a small hitch every two seconds for
  keyboard-only players is gone), only the bound keys are polled, long song lists draw only the rows
  in view, and the audio output is opened at start-up.
- A song that won't play no longer stops the jukebox or disappears from your lists; it's skipped
  for the session. Apple Lossless (.m4a) files play now.
- Repeat and Shuffle behave better at the end of a list.
- Various smaller fixes and sturdier handling of faults.

## 1.6.2 - 2026-11-02

- No gameplay changes: the jukebox is the same as 1.6.1; only the download is packaged differently.
- One-step install: the zip now holds a single FFRS folder with everything in it, Ultimate ASI Loader
  included, to drag into the FINAL FANTASY RESONANCE folder. The readme, changelog and license no longer
  land loose in the game folder; they're on Nexus and GitHub. The loader's license sits next to it in
  Win64\, so scripts\ only holds the jukebox's own files.

## 1.6.1 - 2026-10-31

- Fixed DualSense and other controllers that go through Steam Input not working in game since 1.6.0.
  The jukebox no longer patches XInput itself; it only reroutes the game's own calls, so Steam's
  controller support stays in the chain. Thanks to SenpaiOppai3 for the heads up on the bug.

## 1.6.0 - 2026-10-30 - Improved controller support

- Controller combos are rebindable in the Controls tab: the button to hold (LT by default) and each
  action. The game no longer sees the combo buttons while the hold button is down, so LT + D-pad no
  longer also does whatever the D-pad does in the game.
- Hold + Y (rebindable) steps through the views like F9. The full menu opens ready for the controller:
  D-pad or left stick to move, A to choose, B to back out (it presses Back where the menu shows one).
  The game doesn't see the controller meanwhile, and the menu remembers where you were for next time.
  A click or the mouse wheel hands the menu back to the mouse.
- Hold + right stick moves the menu or the mini player.
- Music by place: under "Music for", Battles, Field, Towns and Dungeons can each have a list of their
  own (with its own Shuffle), the game's own music, or follow "Play from". Thanks to NetalyaTaeris for
  the extra customization suggestion.
- New setting, "Game music in Vision shrines" (General tab, off by default).
- Changing the list that's playing now crossfades to a song from it, unless the current song is in it.
- Leaving a place left to the game's music carries on with the song that was waiting, if it belongs.
- The status line says which kind of place you're exploring.
- The key reminder at the foot of the menu is cleaner, includes the controller combo, and can be hidden
  ("Hide the key reminder", General tab).
- Fixed an ear-splitting buzz that could happen as the game started: the overlay now hooks in before
  the game's sound starts.
- Help text in the settings wraps instead of running off the window.

## 1.5.0 - 2026-10-29

- New setting, "New song on a new map" (General tab, off by default): entering another map, such as
  from the field into a town, moves on to the next song once the map has loaded.
- New setting, "Pick up where it left off after battles" (Battles tab, on by default). Without a
  battle music list, a song the game cut off during a battle now starts again where it was rather than
  skipping ahead; turned off, the next song plays after each battle.
- Save points no longer hand the music back to the game.
- A song the game won't start in one place is skipped there instead of being removed from your lists
  for good.
- Thanks to Cloudjr5 for the suggestions.

## 1.4.2 - 2026-10-28

- Vision attacks no longer interrupt your battle song. Their movie was mistaken for the battle ending, so
  the game's battle theme came in and the next battle song started afterwards; now the song carries on
  straight through. Thanks to Obsidianpunchbowl for the catch.

## 1.4.1 - 2026-10-28

- New setting, "Loop the battle song" (Battles tab, off by default): the song picked as a battle starts
  keeps playing on a loop until the battle ends, instead of moving on to the next one.

## 1.4.0 - 2026-10-28

- Boss battles keep the game's own music, as the developers intended: a new setting, "Game music in
  boss battles" (on by default). The status line in the menu says "Boss battle" during one.
- Talking to townsfolk, shops, the inn, bulletin boards and the like no longer hands the music back to
  the game; only story scenes count as cutscenes now.
- The mini player can hide itself during cutscenes ("Hide during cutscenes", on by default) and while
  talking ("Hide while talking", off by default), and comes back when they end.
- Battle music has a Shuffle of its own, separate from the main Shuffle. Battle and exploring music
  also keep separate shuffle orders and Previous histories, so neither disturbs the other.
- The settings window is reworked into General, Battles and Controls tabs, with one On/Off switch per
  option. It can be resized and remembers its size.
- Works alongside PolarWizard's ultrawide fix again: the jukebox no longer hides the game function the
  fix looks for.
- Boss fights no longer start a battle song in the background, story scenes no longer flicker the music
  back on between their parts, and a key waiting to be rebound stops waiting when you leave its tab.

## 1.3.0 - 2026-10-27

- The now-playing popup also shows the current song when a battle starts and when it ends. A new
  setting, "Show the song on battle start and end" (on by default), turns it off.
- Thanks to Obsidianpunchbowl for suggesting the battle popup.
- Repeat is now a button next to Shuffle, in the full menu and the mini player: click it to switch
  between off, repeat playlist and repeat song (shown with a small 1).

## 1.2.0 - 2026-10-27

- New setting, "Let the victory fanfare play" (on by default): winning a battle fades the jukebox out
  for the game's own victory fanfare, then goes straight back to your exploring song once the
  battle is over.

## 1.1.0 - 2026-10-27

- "Play during" is now three toggles, Exploring, Battles and Cutscenes, so any mix works, including
  battles only. Your old choice carries over.
- Thanks to AlucardLockheart for suggesting a battles-only option.

## 1.0.0 - 2026-10-27

First release.

- In-game jukebox menu (F9) in FINAL FANTASY RESONANCE's own menu style, plus a mini player.
- Plays any of the game's 196 playable songs, split into Themes and Jingles, with readable names.
- Plays your own music (mp3, ogg, flac, wav, m4a, aac) from a `jukebox` folder, levelled to match the
  game's music and following the game's Music and Master volume. Subfolders become playlists.
- Modes: Just Exploring, Exploring and Battles, or Exploring, Battling, and Cutscenes.
- Separate battle music, with the exploring song picking up where it left off afterwards.
- Favorites, your own playlists, hide songs, rename songs. Playlists show as cards with Play and
  Shuffle; inside one, drag a song by its title to reorder (Favorites too).
- Shuffle without repeats, repeat modes, crossfade between songs, resume the last song at start.
- Rebindable hotkeys (F9 menu, 7/8/9/0 transport, -/= volume, hold Left Alt for the cursor) and
  controller combos (hold LT + D-pad).
- Steps aside for pre-rendered movies that have their own soundtrack.
- Finds and leaves out the game songs whose audio is missing from the game's files.
- Volume rises smoothly and your own files can never clip.
