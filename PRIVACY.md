# Privacy Policy

**Stealth Mission 89**, published by Playspoon. Last updated: 30 December 2026.

This policy covers the game on all systems, including the browser version at stealth-mission.com,
and the public server list at sm-master.playspoon.com. Older versions of the game may lack some of
the features described here.

## In short

- The game has no accounts, advertising, analytics or telemetry, and sends no crash reports.
- Single player works offline. Your settings, saves, recordings and logs stay on your device.
- When it starts, the downloaded game asks stealth-mission.com whether there is a newer version.
  You can turn this off.
- Other data leaves your device only when you use multiplayer, download an optional voice or
  speech model, or turn on Tacview streaming to another computer.
- If you host a game on the public server list, your IP address and the names of your players
  are public while it is listed.

## Data kept on your device

The game stores your settings, key bindings, pilots, campaigns, saved missions, liveries, flight
recordings, downloaded voice models and log files on your device. The browser version uses the
browser's local storage. [docs/files.md](docs/files.md) lists the folders.

We do not receive any of these files. Your own backup or sync software, such as OneDrive or Steam
Cloud, may copy them. Logs reach us only if you send them to us, for example in a bug report.
They can contain file paths with your system user name, so check them before you post them.

## Data sent over the internet

### The check for a new version

When the downloaded game shows its main menu for the first time after it starts, it requests a
small file from stealth-mission.com that says which version is the latest. The request carries
your IP address (like any web request) and the version of your game. There is no additional
identifier in that request. If the file names a newer version, the main menu says so. The game
does not download or install anything by itself.

The check is on by default. You can turn it off in the options (*Check for new versions* under
OPTIONS > GAME) or with `--no-update-check` on the command line. The browser version does not make
this request, because the page it is loaded from is always the latest version.

### The public server list

When you open the multiplayer screen or refresh the list, the game requests the list from
sm-master.playspoon.com. The request carries your IP address (like any web request) and the game's
version. There is no additional identifier in that request.

When you **host** a game with the public list switched on (the default), the game sends the list:

- the server's name, port, game version, rules and campaign state;
- the names of the players, what they are doing, and where their aircraft are on the game's map;
- the names and scores of the server's ten best pilots.

The list adds the IP address the report came from, which players need in order to join. All of this
is shown to anyone, in the game and on the list's web page. Reports are sent every 10 to 30
seconds while you host.

### Multiplayer games

Players connect directly to the server they join. That server may be run by another player or a
third party. It receives your IP address, the player name you chose, your actions in the game,
your chat messages and voice transmissions, and any custom livery on your aircraft. It passes on
to the other players what they need, including your name, chat, voice and livery, but the game does
not show them your IP address.

The server saves player names and scores with its campaign. Its log can contain names and chat
messages. Whoever runs the server controls that data, and this policy does not cover what they do
with it.

Multiplayer traffic, including chat and voice, is **not encrypted**. Do not share anything
confidential over it. You can use any player name, and it does not have to be your real one.

The browser version cannot connect to game servers directly, so its multiplayer traffic passes
through a relay at sm-master.playspoon.com. The relay forwards this traffic and does not store its
contents. The game server sees the relay's address instead of yours.

### Microphone

The microphone is used only for these optional features:

- **Radio to other players:** the microphone opens the first time you press the talk key in a
  multiplayer game and stays open while you are in that game. Sound is sent only while you hold
  the key. The game server passes it on and does not record it.
- **Voice orders:** speech is recognized on your device. The sound is not sent anywhere or saved.

### Optional voice and speech downloads

If you choose to download a voice for the air traffic controllers or the speech recognition model,
the game fetches it from Hugging Face, which receives your IP address and the game's version.

### Tacview streaming

Real-time streaming to Tacview is off by default. When you turn it on, it is open only to your own
computer unless you choose another address. It sends flight data, which can include player names,
to the Tacview programs that connect.

## Service providers

| Provider | Purpose | Data it receives |
|---|---|---|
| [Cloudflare](https://www.cloudflare.com/privacypolicy/) | Delivers and protects sm-master.playspoon.com and stealth-mission.com | IP address, request details, and the traffic to these sites, including the browser relay's |
| [Hugging Face](https://huggingface.co/privacy) | Hosts the optional voice and speech models | IP address, game version, the files requested |
| [GitHub](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement) | Hosts the game's downloads, source code and bug reports | IP address, request details, and what you post |

These providers handle data under their own privacy policies and may process it in other countries.
The game also links to Discord, which receives data only if you open the link.

## How data is used

We do not sell personal data or use it for advertising.

## Credentials

The game has no accounts and never asks for a login, an email address or payment details. The only
password it can use is an optional one you set yourself for Tacview streaming. It is used on your
device to check the programs that connect. The game does not save it or send it to us.

## How long data is kept

- **Server list entries** are held in memory only. An entry is removed when the host stops, or 90
  seconds after its last report. Others may have copied what was public.
- **Technical logs** of the server list and relay record IP addresses with the time for relay
  connections and rejected requests. We use them to run the service and prevent abuse, and typically
  delete them after 30 days.
- **Files on your device** stay until you delete them.
- **Data on other people's game servers** is kept for as long as their operators decide.

## Your choices

- Play single player, which needs no connection.
- Turn off *Check for new versions* in the options, so the game does not contact
  stealth-mission.com when it starts.
- Switch off the public server list when you host (`--no-master` on a dedicated server). Players
  can still join by address.
- Choose a player name that does not identify you.
- Leave the talk key and voice orders unused, or deny the game access to the microphone in your
  system's settings.
- Turn off flight recording in the options, and delete recordings, saves, logs and downloaded
  models at any time.

## Your rights

Depending on where you live, you may have the right to access, correct or delete personal data we
hold about you, to object to its use, and to complain to a data protection authority. Where the
GDPR applies, we process the data described here to provide the features you use and because of our
legitimate interest in keeping the service working and secure. We can only act on data we hold,
which is the server list and its logs. For data on another game server, ask its operator.

## Changes and contact

We will publish changes to this policy on this page. Its history is visible in the
[project's repository](https://github.com/dividebysandwich/stealth-mission-89/commits/main/PRIVACY.md).

For questions or requests, open an issue at
<https://github.com/dividebysandwich/stealth-mission-89/issues>. Issues are public, so do not
include personal data. Say that you have a privacy request and we will arrange a private way to
handle it.
