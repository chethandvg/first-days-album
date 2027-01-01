# The album in a room

For a museum, a festival or a waiting room: the page of the album fills a screen, goes through the tracks in a loop, shows large words, and needs nobody. Nothing is recorded, counted or sent, and once the page has been opened it needs no network.

It has not stood in a room yet. The loop, the quiet hours, the way back after a sleep and after a lost loudspeaker are tested with a clock that runs through a month in seconds ([`web/test/show.test.mjs`](../web/test/show.test.mjs)). Let it run for a day before you open the doors.

## The address

Open the page with `?mode=installation` and what you need of the rest:

| In the address | What it does | Without it |
|---|---|---|
| `mode=installation` | full pictures, large letters, no controls | the ordinary page, with a button for the full screen |
| `tracks=1,2.3,3` | which tracks, in which order; a version after a dot | all three, each in its first version. The loop then begins with track 2, which plays at once, while Genesis can be made meanwhile |
| `from=9&to=18` | open from 9:00 to 18:00 by the clock of the machine; dark and silent for the rest of the day. `from=20:30&to=2` goes over midnight | open day and night |
| `volume=0.8` | the volume, from 0 to 1 | 1 |
| `link=https://...` | the address in the QR code, at most 106 characters; `link=none` shows none | the address of the page itself, and none on `localhost` |

For example `?mode=installation&tracks=2.1,1&from=10&to=17`. What cannot be understood in the address is said on the ordinary page and has its usual value.

## Start

The pictures begin at once. **The sound begins when somebody presses Start**, as browsers ask. The page remembers that it was pressed: after the machine has been switched off at night, the sound comes back by itself if the browser allows it (the first flag below).

Before a track with a heartbeat the title says so, in large letters and for 16 seconds, in silence: long enough to read it and to walk on. The other titles stand for 8.

The desk with Start, the volume and "Sound off" goes away after 20 seconds, and with it the pointer. A key brings it back, or a finger held on the screen for three seconds. Visitors who touch the screen change nothing.

Genesis is rendered on the machine before it plays for the first time and is then kept, however many tracks the list has. If it comes first in your list, its title stands for that time, about half a minute, and says how far it is.

## The machine

- A small computer with 8 GB of memory or more, for Genesis needs about 1.1 GB for half a minute. On a machine with less, leave Genesis out: `tracks=2,3`. Each of those needs about 100 MB.
- A screen of any shape; the pictures have a wide and a tall form. The large words are made to be read from about ten metres on a screen whose shorter side is 60 cm or more: a word is about 8 % of the height.
- Switch off in the system what would come in between: sleep, the screen saver, updates during opening hours, notifications. The page also asks the browser to keep the screen on.
- Let the system start the browser after switching on, with the address above.

To serve the page from the machine itself, build it once ([`web/README.md`](../web/README.md)) and start `node serve.mjs` with the system; the address is then `http://localhost:8851/?mode=installation`.

A page on `localhost` cannot know the address under which visitors find the album, so both commands below give it with `link=`: it becomes the QR code. Without `link=` there is no code on the screen; then leave out the last sentence of the card for the wall.

### Chrome, Chromium or Edge as a kiosk

```bash
chromium --kiosk --autoplay-policy=no-user-gesture-required --noerrdialogs --disable-session-crashed-bubble --disable-pinch --overscroll-history-navigation=0 "http://localhost:8851/?mode=installation&link=https://chethandvg.github.io/first-days-album/"
```

`--kiosk` fills the screen without tabs. `--autoplay-policy=no-user-gesture-required` lets the sound come back after a restart. The others keep messages and gestures away. Do not use a private window: it forgets the page and that Start was pressed. Alt+F4 ends it.

### Firefox

`firefox --kiosk "http://localhost:8851/?mode=installation&link=https://chethandvg.github.io/first-days-album/"`, and in `about:config` the setting `media.autoplay.default` at `0`.

These lines follow the browsers' own documentation; they have not been tried on a kiosk machine yet.

## What it does by itself

| What happens | What it does |
|---|---|
| The machine slept for more than a minute | the track begins again |
| The loudspeaker is gone for ten seconds | the picture goes on by the clock, and every 30 seconds the sound is asked for again; it comes back at the place of the picture |
| Genesis finds too little memory | it is passed over, and the other tracks go on |
| A fault in the page | it opens itself again after 30 seconds |
| Days go by | nothing grows: eight buffers of half a second go round, and three tracks at most are kept; Genesis, which is the dearest to make, stays once it is there |
| Still parts of the picture | the words and the code move slowly, by up to 5 % of the screen in about ten minutes, so that nothing burns in |

## How loud

A page cannot know how loud it is in the room. Set it by ear, and for people who stay all day by a meter:

1. Stand where visitors stand. Two people have to be able to talk in front of the screen without raising their voices.
2. Think of the staff. For work, NIOSH recommends at most 85 dBA over 8 hours, and half the time for every 3 dB more: 4 hours at 88 dBA. For listening, the WHO's reference is stricter, 40 hours a week at 80 dB, and for children 75 dB (both in [audio-safety-math](https://github.com/chethandvg/audio-safety-math#exposure-limits-referenced)). An installation at the level of a conversation is far below all of them. If a meter at the nearest workplace shows more than 65 dBA, turn it down.
3. With headphones, set the amplifier so that its loudest place is comfortable, and fix it there.

The tracks are equally loud on average, -22 LUFS as the page plays them. In tracks 2 and 3 the loudest moment lies at most 8 LU above that average, and the largest step up to such a loud place comes in the second version of track 2, where the beat begins at 0:24. **Genesis has one sudden loud place:** at 0:36, after near silence, chimes ring out within half a second, about 12 LU above the average of the piece. Set the level by that place, or leave Genesis out where people work or wait: `tracks=2,3`, or `tracks=2` where no heartbeat should be heard. Where people have to wait or work beside it, a pause is kind: use `from` and `to`, or a second screen without sound.

Please do not offer the sound to be held to a pregnant belly, and do not write that it does something for anybody. Nothing of that is known.

## A card for the wall

Track 3 and the end of track 1 are about the heartbeat of human embryos. Some visitors have waited for that sound for years, and some have lost it. Tell them before the room and not in it, so that they can choose. If the installation stands where people cannot walk past it, such as the waiting room of a clinic, take `tracks=2`.

> **First days album**
> Music about the first weeks of life, made note by note by a computer from numbers that people have measured: how often a cell divides, how a clock in cells counts out the spine, how fast a heart beats in week six.
> Nothing here is a recording. The ticks of the clocks and the first cell divisions keep measured time; the heartbeats follow the measured median of each week, and what lies between two of them is an assumption. In "Genesis" the waking egg follows a model, and some times are assumptions. The rest is composed, and that anything sounds, and how, is a choice.
> Two of the three pieces let you hear the heartbeat of an embryo, made by a computer. The piece called "Thirty-nine" does not.
> Music and pictures by Chethan Dandebala Venkatarama, CC BY 4.0. The code on the screen opens the album on your own phone.

If you leave out tracks, change the sentences about "Genesis" and about the heartbeat. The last sentence belongs to the code on the screen: leave it out where none is shown.
