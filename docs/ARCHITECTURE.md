# Architecture

How the driver works. The diagrams show the main paths only. The code is the reference.

## Components

```mermaid
flowchart LR
    remote["Remote Two/3<br/>(core)"]
    subgraph driver["uc-intg-appletv"]
        lib["ucr-integration<br/>WebSocket, mDNS, sessions,<br/>entity states, setup and voice runs,<br/>artwork store"]
        cmd["Command handlers<br/>driver/handlers.rs"]
        vh["Voice handler<br/>driver/voice.rs"]
        flow["Setup flow<br/>setup/"]
        mgr["Device manager<br/>driver/manager.rs"]
        lnk["DeviceLink<br/>one per actor<br/>driver/link.rs"]
        store[("config.json, cache_*.json<br/>config_store.rs")]
        dev["AppleTvActor<br/>one per Apple TV<br/>device/actor/"]
        disc["Discovery<br/>device/discovery.rs"]
    end
    ratv["ratv library<br/>Companion + MRP"]
    atv["Apple TV"]

    lib -. "driver found" .-> remote
    remote <-- "WebSocket: requests, responses, events" --> lib
    remote -- "GET /artwork/{name}/normal" --> lib
    lib -- "entity commands, browse" --> cmd
    lib -- "voice sessions" --> vh
    lib -- "setup pages" --> flow
    flow <--> store
    flow -- "start a device without an actor,<br/>stored password entered again" --> mgr
    flow -- "scan" --> disc
    flow -- "pairing" --> ratv
    store -- "device changes" --> mgr
    mgr -- "found values" --> store
    mgr -- "add devices and entities" --> lib
    mgr -- "start" --> lnk
    mgr -- "start, Stop, UpdateConfig,<br/>PasswordStored" --> dev
    dev -- "ConfigChanged, Panicked" --> mgr
    lnk -- "Panicked" --> mgr
    cmd -- "Command, Browse,<br/>StandbyEnded" --> dev
    vh -- "VoiceStart, VoiceAbort,<br/>audio (queue of the session)" --> dev
    dev -- "DeviceEvent:<br/>Change, Status, MediaPlayer,<br/>PasswordNeeded, AccessDenied" --> lnk
    lnk -- "Connect, Disconnect,<br/>StandbyEnded" --> dev
    lnk -- "updates, connection" --> lib
    dev -- "save cache" --> store
    dev -- "find address" --> disc
    dev -- "images" --> lib
    dev <--> ratv
    ratv <--> atv
```

- `ucr-integration` serves the Integration API: the WebSocket connections, the mDNS announcement,
  the Remote sessions with standby and subscriptions, the last attributes of each entity, the setup
  runs and the voice sessions.
- The device manager (`driver/manager.rs`) is a local task. It adds each device of the `DeviceStore`
  (`config.json`) with one entity of each kind (`EntityKind`) to the library, and starts the device
  actor and the link of each device. It follows the changes of the store: the setup flow writes the
  devices to the store, and the manager adds, changes or removes them. The manager saves the
  values that an actor finds on the network (`ConfigChanged`): name, ids and address. It waits
  for the write, so the store has them before it reads the next change. It stores a value only
  where the stored device still has the value from before, so a setup change stays. A setup write
  that has the stored values from before keeps the found values in memory, for example after a
  failed write. A setup keeps the values that an actor found and stored while the setup ran, where
  the setup did not change them (`DeviceSetup::merge`, see below); a restore does not merge and
  undoes them until the device finds them again. When the device gets a new name, the manager
  gives it to all entities but the media player. The actor gives it to the media player, see
  [State changes](#state-changes).
- The link (`driver/link.rs`) connects one actor to its device in the library. It turns the
  `Wanted` value of the library into `Connect`, `Disconnect` and `StandbyEnded`, the status of
  the actor into the connection of the device, the changes of the actor into entity updates, and a
  new media player definition of the actor into a new definition in the library.
  See [Connection in the library](#connection-in-the-library) and [State changes](#state-changes).
  While the status is `AuthError` because the device rejected the credentials (`rejected`), it
  marks the device in `LostPairings` (`driver/lost_pairing.rs`), a set of device keys that the
  setup flow reads. A second set, `PasswordMarks` in the same file, holds the devices that need
  an AirPlay password: the link sets and clears that mark from
  `DeviceEvent::PasswordNeeded(bool)`, see
  [Refused AirPlay password](#refused-airplay-password). A third set, `AccessMarks`, holds the
  devices whose Apple TV allows only people of its home: the link sets and clears that mark
  from `DeviceEvent::AccessDenied(bool)`, see [Home-only access](#home-only-access).
- The command handlers (`driver/handlers.rs`) parse each command of the library and send it to
  the actor. The command handlers of a device and its link share a release gate
  (`driver/release_gate.rs`), see [Connection in the library](#connection-in-the-library).
  The voice handler (`driver/voice.rs`) relays a voice session to Siri in the actor.
  Both hold the address of the actor of their device (`DeviceAddr`). A device has at most one
  running actor and one link at a time, from when it is added until it is removed. After a
  panic of the link, the old actor can still be stopping. See [Panics](#panics).
- The tasks of the driver run on one thread (Tokio `current_thread` and a `LocalSet`). Each device
  actor is a Tokio task on that thread (`device/actor/ctx.rs`). It handles one message, or the
  callback of one ended future or timer or of one stream item, at a time. It schedules them as
  actix 0.13 does: up to 256 queued messages, then one pass over its futures and streams, which runs
  the callbacks of the ended futures and of each ready stream item. The table in `ctx.rs` lists
  the rules. A canceled timer never runs its callback. The manager, the link and the handlers send
  to the actor with `DeviceAddr`.
- Each actor sends its `DeviceEvent`s on the channel of its link, and its `ConfigChanged` on the
  channel of the manager.
- `config.json` holds the devices, their pairing keys and their AirPlay passwords. The password
  is the optional field `airplay_password` of a device (`DeviceConfig::airplay_password`, type
  `AirplayPassword`): a text of 1 to 255 characters, stored unchanged as plain text. A device
  without a password has no such field. The `Debug` text of `AirplayPassword` is `***`, so a log
  of a device config does not show the password. A `cache_<device>.json` file per device
  holds the app list and the audio outputs, in the data directory of the library
  (`config::data_dir`). The library writes each file (`ConfigStore`).
- `FileStore` in `config_store` writes the cache files on one task, so the actors do not wait
  for the disk.
- The library writes the log (`ucr_integration::logging`). `main` starts it and names the log
  targets of the driver: the driver itself, ratv and ucr-integration. The log level page of the
  library setup flow sets the level, and the library keeps it in `log_level.json`.
  `UC_LOG_LEVEL` and `RUST_LOG` set the level when the page has not set one. `logging` has
  only helpers that keep texts from the Remote short and on one line.
- The artwork store of the library (`ucr_integration::artwork`) takes the images that have no
  URL: it scales them, keeps them in the folder `artwork` of the data directory (16 MB by
  default) and serves them on the WebSocket port as `GET /artwork/{name}/normal`. Each Remote
  gets the URL with the address that it is connected to. Each device actor has its own scope
  of the store (`device/actor/artwork.rs`). The artwork id of the Apple TV names an image, so
  the same image keeps its URL. The manager removes the images of a removed device.
- App icons (`device/actor/app_icons.rs`): after an app list read, the actor reads the icon of
  each app over Companion, one request at a time, when the list changed or the store lacks an
  icon. The icons are kept images of the artwork store (folder `artwork/kept`, at most 10 MB,
  apart from the 16 MB), named by bundle id. An item without an image shows the icon of its
  app (`Snapshot::image`). The icon is never an image of the item.
- `tools/remote-sim` runs the driver against a simulated Remote for tests.

Stop: at Ctrl-C (SIGINT) or, on Unix, SIGTERM, the library closes each Remote connection with the
WebSocket close code 1001, ends the mDNS announcement and waits up to 5 s for the connections. On
Unix, the driver catches the signals from its start on (`ShutdownSignal`); elsewhere Ctrl-C is
caught once the driver waits for it. A signal that is caught while the driver starts stops it when
the start is done. After the library has released the held buttons and closed the
connections, the device manager sends `Stop` to each device actor and waits up to 1 s for them
(`STOP_WAIT` in `driver/manager.rs`): each actor ends what a held button left running on the
Apple TV, see the press-and-hold section. Without this, the runtime would drop the actors
without their stop. Then the queued caches are written. A second Ctrl-C or SIGTERM during the
stop ends the driver at once.

### Panics

The library catches a panic of a command, setup, browse or voice handler. A panic of the actor or
the link of a device restarts the device, at most 3 times in 10 minutes; then the device stays
unreachable, without an actor, until a setup of the device finishes or the driver restarts. A
setup that pairs the device, pairs it again or saves its options asks the device manager to start
it (`ManagerHost::start_again` in `driver/host.rs`), so it also starts when the setup stores the
same values. A restore of a backup that differs from the configured devices asks for each device
of the backup, so a device that the backup does not change starts too. The request and the store
change of one setup can reach the manager in either order: the first one starts the device, the
second one finds an actor, and a changed configuration then goes to that actor. A device with an
actor ignores the request. A panic of the device manager or of the cache file writer stops the
driver, and the Remote starts it again. The details are in the module docs of `src/panics.rs`.

## Setup pages

The setup runs on `DeviceSetupFlow` of the library. `AppleTvSetup` in `src/setup/mod.rs` gives it
the Apple TV steps: the search, the pairing with the PIN page or the AirPlay password page, the
page with the device options,
and the own actions of the menu. The library shows the common pages: the advanced setup page,
the address page, the `No device found` and `No new device found` pages, the choice of the found
Apple TV, the menu, the choice of a configured device, and the backup, restore and log level
pages. It removes a device, and it stores the devices in the `DeviceStore`. The Remote shows the
intro page, from `resources/driver.json`.

The normal setup searches the network and has no address field. The checkbox _Advanced setup_
(`uc.expert`) on the intro page chooses the advanced setup: in a first setup, a reset or an add, a
page to search, to enter the IP address, or to restore a backup (restore not for add); in the
menu, backup, restore, the log level (`log_level`, a library page) and the own action `pair`.
The device page and the options page show the IP address, the Siri protocol and the play/pause
option only in the advanced setup.

```mermaid
stateDiagram-v2
    state "Setup ends: Ok or error" as Done

    [*] --> Scan: first setup
    [*] --> Advanced: first setup, advanced
    [*] --> Menu: reconfigure

    Advanced --> Scan: search
    Advanced --> Address: address
    Advanced --> Restore: restore
    Menu --> Scan: add, reset
    Menu --> Advanced: add, reset (advanced)
    Menu --> Options: configure_device
    Menu --> Pin: pair (advanced)
    Menu --> Done: pair (advanced) not found, failed or timed out
    Menu --> LogLevel: log_level (advanced)
    Menu --> Backup: backup (advanced)
    Menu --> Restore: restore (advanced)
    Menu --> Remove: remove

    Scan --> NotFound: none found, or only configured ones (add)
    NotFound --> Scan: next
    Scan --> Choice: Apple TVs found
    Scan --> Done: scan failed
    Address --> Address: empty or invalid address, none found, or only configured ones (add)
    Address --> Pin: one Apple TV at the address
    Address --> Done: pairing failed or timed out
    Address --> Choice: Apple TVs found
    Address --> Done: scan failed
    Choice --> Pin: pairing started
    Choice --> Done: pairing failed or timed out
    Pin --> Pin: wrong PIN, new pairing (at most 2 times)
    Pin --> Device: PIN checked
    Device --> Done: stored
    Pin --> Done: pair, stored
    Pin --> Done: third wrong PIN, pairing failed or timed out
    Options --> Done: stored
    LogLevel --> Done: saved
    Restore --> Done: stored
    Backup --> Done
    Remove --> Done: removed
    Done --> [*]
```

For an Apple TV that announces `Require Password`, the page `AirPlay password` takes the place of
`Pin` in the diagram, with the same transitions.

- The intro page is in `resources/driver.json`, with the checkbox `uc.expert`. Its label is in
  English, like the rest of the page. The ids of the library fields start with `uc.`; the ids of
  the own fields (`info` on the intro page, the PIN page and `Configure <name>`, `pin`,
  `airplay_password`, `device`, `address`, `global_volume`, `siri_mode`, `play_pause_key`) do
  not.
- `locales/en_US.json` gives own English texts for some library pages, with the keys of the
  library. Other languages keep the library texts.
- While pairing starts, the page `Connecting to <name>` is shown. A start that takes longer than
  `Network::pair_time_limit` (30 s) ends the setup with a timeout error.
- The PIN page is shown only when pairing could start. After a wrong PIN, the Apple TV shows a new
  PIN for the next pairing. So a wrong PIN starts a new pairing and shows the PIN page again with an
  error. Right after a wrong PIN, the Apple TV refuses a new pairing for a short time: the driver
  tries the start again each second, for up to 10 s. Only an error for which
  `ratv::Error::is_transient` is true is tried again, and never at the first start of a setup. The
  30 s limit covers all tries. The third wrong PIN, or another pairing error or timeout, ends the
  setup with an error. The driver refuses an empty PIN or one with a non-digit and shows the page
  again.
- An Apple TV with `Require Password` on in its AirPlay settings shows no PIN, and its pairing
  ends with the AirPlay password in place of the PIN. The Apple TV announces the setting in
  mDNS. ratv reads it, and `Found::password_required` holds it; a value that ratv cannot read
  counts as not required. When it is set, a pairing shows the page `AirPlay password` in place of
  the PIN page, with the password field `airplay_password`, also for `pair` and for a configured
  device with a stored password. A stored password is never used for a pairing: it can be an old
  one.
- The password is used as entered and is not trimmed. An empty password shows the page again with
  `Enter the AirPlay password.`, and one of more than 255 characters with
  `The AirPlay password is too long (255 characters at most).` Nothing is sent for them, and the
  pairing stays as it is. The driver sends no pattern and no value for the field.
- `Network::finish_with_password` ends the pairing with the password. A pairing that ends shows
  that the Apple TV accepted the password, so the setup makes no other connect to check it. The
  password is stored with the device. A pairing with the PIN page keeps the stored password of a
  configured device.
- A password that the Apple TV does not accept follows the rules of a wrong PIN: a new pairing
  starts, and the password page shows again with
  `The Apple TV did not accept the AirPlay password.` The third one ends the setup with that
  text, and nothing is stored. So one setup sends at most 3 wrong passwords.
- The PIN page has a text line that says what to do when the Apple TV shows no PIN. It is for an
  Apple TV with the setting on that does not announce it yet.
- The own action `pair` first searches for the configured device (`Network::find`) and shows
  the page `Searching for Apple TV devices` during the search. If it is not found, the setup
  ends with an error.
- The choice of a configured device marks a device that rejected the credentials:
  `! <name> (<key>): Pair again`. An own action (`configure_device`, `pair`) has the first
  marked device selected. `AppleTvSetup::attention` reads the mark from `LostPairings`, without
  a wait: the link of the device sets it while the status of the actor is `AuthError` with
  `rejected` (`ratv::Error::is_auth`), and the manager removes it with the device. `AuthError`
  because another device answers at the address (`is_other_device`) is not marked: pairing
  again may not fix it. A device that cannot be reached is not marked. A device is marked only
  after a connect failed this way since the driver started. With one device, the library shows
  no choice, so the mark is seen only for `remove`.
- A second mark is for a device that needs an AirPlay password:
  `! <name> (<key>): AirPlay password needed`. It is set when, in the last MRP connect of the
  device, the Apple TV asked for a password that the driver did not have, did not accept the
  stored one, or had locked its password check. `attention` reads it from `PasswordMarks`
  and returns `Pair again` first, so a device with both marks shows `Pair again`.
  The mark ends when MRP connects, when a setup stores an AirPlay password for the device (also
  the stored one, entered again), and when a setup or a restore stores another AirPlay password,
  pairing, address or ids. The manager removes it with the device and after a panic of the
  device. A disconnect keeps it. See [Refused AirPlay password](#refused-airplay-password).
- A third mark is for a device whose Apple TV allows only people of its home:
  `! <name> (<key>): Change Allow Access on the Apple TV`. It is set when the Apple TV refused
  an MRP connect of the device because of its `Allow Access` setting. `attention` reads it from
  `AccessMarks` and returns it last, so a device that also has another mark shows that one. See
  [Home-only access](#home-only-access).
- A pairing does not start with a found Apple TV whose search value says that `Allow Access` is
  `Only People Sharing This Home` (`Found::home_only`, from `Device::pairing_disabled` of ratv):
  `pair_with` ends the setup with `AUTHORIZATION_ERROR` and
  `The Apple TV allows only people of its home. Change "Allow Access" in its AirPlay settings
  and try again.` before the page `Connecting to <name>`. A value that is not known counts as
  off. A pairing start that the Apple TV refuses for the setting (`ratv::Error::is_access_denied`)
  ends with the same kind and text, and is not tried again.
- The device page (`device`) follows the PIN or the AirPlay password of a new device. It has the
  `global_volume` option, and in the advanced setup the address, the Siri mode and the
  play/pause option (`play_pause_key`). A field that the page does not show keeps its value; the
  address follows the address rule below.
- Address rule (`device_address`), for every setup path: an entered address in a shown field is
  the manual address. Otherwise the address stays while the own Apple TV of the device still has
  it, or while the search did not find its Apple TV; else the device takes the address of the
  found Apple TV, its own or a new link, if it has one. An empty field ends the manual address;
  without the field, the manual address stays only when the address stays. With an empty or
  hidden field, a link to another Apple TV always ends the entered address. The address page is
  the field of a pairing: only the found Apple TV that has the typed address and stores it gets
  it as the entered address.
- `configure_device` searches the network and shows the options page: an Apple TV on the
  network to link the device to (its ids), the `global_volume` option, and in the advanced setup
  an optional IP address, the Siri mode and the play/pause option.
  The list hides the Apple TVs of other configured devices. When the device itself is not
  found, the list ends with a selected item that keeps the ids. When the search finds no Apple TV
  other than those of other configured devices, the page has no list; the other options are saved
  in each case. The Apple TV of the device itself keeps the stored ids; another Apple TV gives its
  ids. The address follows the address rule.
- The options page of `configure_device` (`Configure <name>`) has the password field
  `airplay_password`, labeled `AirPlay password`, in three cases: the Apple TV of the device was
  found and announces `Require Password`, the device has the mark `AirPlay password needed`, or
  the device has a stored password. While the device is marked, the page shows
  `The Apple TV asks for an AirPlay password.` above the field, because a setup with one device
  shows no choice of the device. An empty field is always accepted and keeps the stored
  password; a device without one stays without one. A password of more than 255 characters shows
  the page again. The setup makes no connect to check the password.
- While the device has the mark `Change Allow Access on the Apple TV` and not the mark
  `AirPlay password needed`, the options page shows
  `The Apple TV allows only people of its home. Change "Allow Access" in its AirPlay settings
  to get media info, volume and outputs.` as its first field.
- A password of the options page reaches the actor in one of two ways. Another password than the
  stored one is a store change, and the actor gets it with `UpdateConfig`. The stored password,
  entered again, changes nothing in the store, and an equal configuration is not sent to the
  actor. So the setup then calls `ManagerHost::password_stored` (`HostRequest::PasswordStored`
  in `driver/host.rs`), and the manager sends `DeviceMsg::PasswordStored` to the actor of the
  device. A device without an actor gets none: a new actor tries the password at its first
  connect. The setup sends this request only for an equal password that is not empty. With a
  request for another password too, the request and the store change could reach the actor in
  either order, and one password more would be sent. What the actor does with a stored password
  is in [Refused AirPlay password](#refused-airplay-password).
- `DeviceSetup::merge` keeps what an actor found and stored while a setup ran, where the setup
  did not change it, when the library stores a device in place of the stored device with its id.
  A restore does not merge. The rules are in the doc of `merged` in `src/setup/mod.rs`.
- The library runs one setup at a time, and aborts the setup when its Remote sends
  `abort_driver_setup` or disconnects, and when the setup takes longer than `UC_SETUP_TIMEOUT`
  (no limit by default, `0` turns it off). An abort drops a running scan or pairing. Nothing is
  stored before the last page.
- Discovery (`discovery::scan_apple_tvs`) is a multicast mDNS scan of 3 s. With an IP address,
  that host is asked first (`ask_host`; an IPv6 host is asked from an IPv6 socket). If it does
  not answer, the multicast scan keeps only the devices with that address. Adding a device lists
  only the Apple TVs that are not configured. A first setup and `reset` list all.
- A failed search ends the setup with the kind of its error (`discovery_failed`): `TIMEOUT`,
  `CONNECTION_REFUSED` or `OTHER`. `configure_device` shows its page without the list instead.
- The name and the model of a found Apple TV lose the characters that break a log line, and
  each is cut to 255 characters (`clean_text`), so that the device passes the check of a stored
  device. A name that is then empty becomes the model, or `Apple TV` when the model is empty
  too (`found_name`). The running driver cleans the name it finds at a connect in the same way,
  and keeps the stored name when the found one is empty. Identifiers are never changed: an Apple
  TV whose main identifier is empty or fails the check is left out, and such a further identifier
  is not stored (`usable_id`).
- A first setup and `reset` replace all devices, but only when an Apple TV is paired. They keep
  the key, name and options of the configured device that matches the paired Apple TV
  (`matching_config`, `paired_config`). The entity ids then stay the same. The address follows
  the address rule.
- The backup is the device list of `config.json`. It holds the pairing keys and the AirPlay
  passwords, and the note of the backup page names both. The library checks
  the pasted list; each device is checked like a device of `config.json` (`DeviceConfig::check`).
  A bad identifier, key or pairing key refuses the list. Another value that cannot be used
  takes its default or is dropped, with a warning in the log. Fields that the driver does not
  know are kept. Invalid text shows the page again. The text is not logged, only the device
  name in a warning.
- After a store change, the manager changes the devices. A new device gets a new actor with
  empty lists. A changed device keeps its actor, if it has one (see [Panics](#panics)), and its
  lists, and gets the new configuration (`UpdateConfig`). A changed device without an actor
  starts again with the new configuration. While a connection is wanted, the actor connects
  again when the pairing id, the credentials, the address or the device ids changed. Another
  AirPlay password alone does not close the connection, see
  [Refused AirPlay password](#refused-airplay-password). A removed
  device and its entities are removed from the library first. Then its
  actor, if it has one (see [Panics](#panics)), stops and deletes its cache file. Entities that
  stay keep their state and their subscriptions.
- With a manual address, the store keeps the entered address. An address that the actor finds
  for such a device stays only in memory, until a setup changes the address or the manual
  address setting, or until the driver stops. A setup write that changes neither keeps the
  found address in memory, so the actor does not connect again. A setup that ends the manual
  address and keeps the address stores the found address.

## Device connection

`DeviceStatus` in `src/device/mod.rs`, changed by `AppleTvActor` in `src/device/actor/`.

```mermaid
stateDiagram-v2
    [*] --> Disconnected
    Disconnected --> Connecting: Connect, command, reconnect timer
    Disconnected --> Connecting: new pairing, address or ids while wanted
    Connecting --> Connected: connected
    Connecting --> Connecting: new pairing, address or ids [connect starts again]
    Connecting --> Disconnected: failed, not found [reconnect timer]
    Connecting --> Connecting: failed, not found after a Connect while it ran [unavailable, connect starts again]
    Connecting --> Disconnected: Disconnect
    Connecting --> Connecting: network not ready [retry every 50 ms, up to 3 s]
    Connecting --> AuthError: pairing not valid
    Connected --> Disconnected: Disconnect [waits up to 2 s for a running command]
    Connected --> Connecting: all protocols closed after 30 s or more [connect at once]
    Connected --> Disconnected: all protocols closed sooner [reconnect timer]
    Connected --> Connecting: 3 timeouts in 60 s
    Connected --> Connecting: new pairing, address or ids
    AuthError --> Connecting: Connect, or new pairing, address or ids while wanted
    AuthError --> Disconnected: new pairing, address or ids while not wanted
```

- Reconnect timer: the `RetryPolicy` of the library with a longest wait of 5 s
  (`retry_policy` in `src/device/actor/reconnect.rs`). 0.5 s after the first failed try, doubled
  for each further one, at most 5 s, shortened at random by up to a fifth. The wait counts from
  the start of the connect that failed, or from the end of a connection that was not stable, and
  is at least 50 ms. The count starts again at a `Connect` or a command while the device is
  disconnected or waits for the network. It also starts again at a `Connect` while a connect runs
  or after a pairing error, and at each connect at once (below). The timer runs only while the
  device is wanted. `Reconnect` in `src/device/actor/reconnect.rs` keeps the
  count, whether a failed connect starts the next one at once, and the 3 s window below, without
  IO, timers or clock reads.
- A `Connect` while a connect runs, for example after the Remote woke: if that connect fails or
  does not find the device, the entities become unavailable and the next connect starts at once
  with a new count. The Remote wants the device now, so it does not wait for the timer. An
  ended 3 s window for a network that is not ready starts again.
- Connect at once: after the loss of a stable connection (up for 30 s or more, the
  `RetryPolicy` limit), after 3 timeouts, and after a new pairing, address, ids or play/pause
  option. The status goes to `Connecting`, so the entities keep their state through this
  connect. Only if it fails do they become unavailable, and the reconnect timer starts. A loss
  of a connection that was up for a shorter time counts as a failed try: the entities become
  unavailable at once.
- `Connected` can have only one protocol open. The actor tries to connect the missing protocol
  again and keeps the status.
- With the MRP join, Companion connects first and the status becomes `Connected`. MRP connects
  next. Commands wait for MRP for at most 0.5 s. Siri over MRP waits for the end of the join.
  If MRP connects while Companion connects, both are used at once and there is no join.
- Each MRP connect sends the stored AirPlay password of the device, if it has one
  (`client_options`): the connect of the device, the MRP join and each missing-protocol try. An
  Apple TV with `Require Password` on asks for it at each MRP connect; Companion needs no
  password. A password error of MRP is not a pairing error: the status stays `Connected` with
  Companion, and there is no `AuthError`. While the Apple TV refused the password, a connect
  leaves out MRP, also the MRP connect alone when Companion fails or is slow. See
  [Refused AirPlay password](#refused-airplay-password).
- After a requested `Disconnect`, the entities keep their state. After a lost connection, they
  become unavailable, unless the connect at once above works.
- The actor closes a connection by dropping its ratv `AppleTv`. When the last clone is
  dropped (a running request can hold one), ratv closes the connection cleanly in the
  background, in at most 1 s, while the tokio runtime runs. At driver exit the runtime
  stops, so open connections close without a clean close.
- `AuthError` stays after a `Disconnect`. There is no reconnect until the next `Connect` or a
  new pairing, address or ids. A command in `AuthError` starts no connect and is refused with an
  error.
- The driver device state does not show `AuthError`. The entities of the device show as
  unavailable, and the log says why. The setup marks a device that rejected the credentials,
  see [Setup pages](#setup-pages).

The actor has its own connect and reconnect logic and does not use the `Supervisor` of the
library, because the `Supervisor` does not fit how an Apple TV connects:

- The `Supervisor` starts its connect function with `tokio::spawn`, so the function and its
  future must be `Send`. The actor is not `Send`: it runs with `spawn_local` on the one thread of
  the driver.
- The `Supervisor` connects only while a Remote uses the device, and ends a connect when no
  Remote uses it. The actor also connects for a command that comes while no Remote uses the
  device (`connect_for_command`).
- The `Supervisor` knows one connection per device. An Apple TV has two protocols, Companion and
  MRP. One can close while the other stays open, and the actor connects it again while the status
  stays `Connected`, see [Missing protocol](#missing-protocol).
- While the network is not ready, the actor tries again every 50 ms for up to 3 s. The
  `Supervisor` has one delay rule for all failed tries, and no short retry window only for a
  network that is not ready.
- The `Supervisor` sets the library connection to `Connected` when the connect function calls
  `Link::connected`, and has no wait for the first changes of the device. The link of the driver
  (`driver/link.rs`) holds `Connected` until the next changes of the actor (`CONNECTED_HOLD`),
  see below.

### Connection in the library

The link (`driver/link.rs`) sets the connection of the device in the library (`connection`):

| Actor status                        | Library connection | Entities               |
|-------------------------------------|--------------------|------------------------|
| `Connected`                         | `Connected`        | shown with their state |
| `Connecting`                        | no change          | no change              |
| `Disconnected` after a `Disconnect` | `Disconnected`     | keep their state       |
| `Disconnected` while wanted         | `Unreachable`      | unavailable            |
| `AuthError`                         | `Unauthorized`     | unavailable            |

- "While wanted" in the table: the `wanted` field of `DeviceEvent::Status` is true. The actor
  wants a connection: a `Connect` or a command asked for one, and no `Disconnect` came since. This
  is the case when the connection was lost or could not be made.
- `Connected` is held until the next `Change` of the actor, at most 500 ms (`CONNECTED_HOLD`).
  The link applies those changes, and the events queued with them, first. So the entities show
  again with the state of the connection, not with the state from before it.
- The library value `Wanted` is true while a Remote uses one of the entities of the device: the
  Remote subscribed to it, is not in standby and did not send `disconnect`. This value is not the
  `wanted` field of the actor. When a Remote starts to use the device (`Wanted::woken`), the link
  sends `Connect` if `Wanted` is true at that moment. `Connect` connects, or reads the state again
  when connected. After a pairing error it tries again. If a connect runs and fails, the next one
  starts at once, see [Device connection](#device-connection).
- When `Wanted` turns false after a `Connect` of the link (`Wanted::released`), the link sends
  `Disconnect`. A release also counts when `Wanted` is already true again: a driver that runs on
  the Remote is suspended with it, and can find `enter_standby` and `exit_standby` at once. The
  command of the press that woke the Remote can then wait in the actor already. So for a release
  with its wake, after which `Wanted` is true, the link sends only `StandbyEnded` in place of
  `Disconnect`. The actor ends the long remote runs that send and a kept hold whose run started,
  and keeps the commands, long runs and hold begins that wait. It closes nothing and stops no
  running connect. It starts the connect and reads the state again, as `Connect` does. The
  `Connect` of the link stays open, so the next standby sends `Disconnect`. The command of the press
  that woke the Remote runs on a task of the library, and can reach the actor before the link
  looks. When the run of that command has started, a later `StandbyEnded` ends it after its first
  step. So the link and the command handlers share a release gate (`ReleaseGate`): it holds its
  own `Wanted`, behind a lock. The first of them that finds the release while `Wanted` is true
  sends `StandbyEnded`, a handler before its command, while it holds the gate. The other then
  sends none. A handler takes nothing while `Wanted` is false, and a refused command does not
  look. The link takes the releases of the gate as seen when it sends `Disconnect` and at a wake
  without an open `Connect`, which is also its start. A release before the
  `Connect` does not count. A command also connects a device when `Wanted` is false. The link
  sends no `Disconnect` for that connection: it stays until `Wanted` turns true and then false
  again.
- `Unreachable` and `Unauthorized` look the same on the Remote. A 503 answer for an entity of the
  device names the reason in its text code: `DEVICE_UNREACHABLE` or `DEVICE_UNAUTHORIZED`.
- A link sends `Connect` at its start if `Wanted` is true. The manager takes `Wanted` right
  after it adds the device, before the entities, so no wake is missed.

## Missing protocol

A connect can end with only Companion or only MRP open, and one protocol can close while the
other stays open (`protocol_lost`). The code is in `src/device/actor/connect.rs`.

- The actor logs what is not available (`lost_features`), clears the state of the missing
  protocol and calls `start_missing`. With the MRP join, MRP is not logged or cleared at the
  connect: the first try is the join, and a failed join logs and clears MRP.
- `start_missing` tries at once, then after each wait in `MISSING_RETRY_STEPS`: 1, 2, 5, 10 and
  30 s. The last wait repeats. A try that still runs, or the wait of a `Disconnect`, does not use
  up a step.
- A try (`retry_missing_at`) calls ratv `connect_missing` at the known endpoints. When the device
  refuses it or an endpoint is not known, it scans for the device (`discovery::find`) and tries
  at the found endpoints. A scan can change the address, ids or name in the configuration.
- When it connects, `use_handle` takes the new handle. The open protocols stay connected, and a
  Companion that stays open keeps its requests and events. The steps start again at the first
  wait. When all protocols are open, no more tries are made.
- No try runs while a Siri session runs or a fast forward or rewind is active: a new handle
  starts the tasks of the connection again. The MRP join is not skipped.
- While the network is not ready, a try runs every 50 ms, up to 3 s.
- A pairing error stops the tries (`stop_missing`) until the next connect.
- An AirPlay password error stops the tries for MRP, see below.
- A refusal for home-only access stops the tries for MRP, see
  [Home-only access](#home-only-access).

### Refused AirPlay password

A password error is an MRP connect that fails for one of three reasons: the Apple TV asks for an
AirPlay password and the connect sent none, the Apple TV does not accept the password that was
sent, or the Apple TV has locked its password check after wrong passwords. The Apple TV locks the
check after 7 wrong passwords. How long the lock lasts is not known. So the driver sends a
password that was not accepted again only when something shows that it may be right now
([ADR 0036](adr/0036-the-airplay-password-is-stored-with-the-device.md)).

- The actor keeps one value, `refused`: nothing, or what the MRP connect with the password error
  sent (a password, or no password). `mrp_allowed` is true unless `refused` holds a value that
  equals the password of the configuration, or `access_denied` is set (see
  [Home-only access](#home-only-access)). The comparison is by the password, so a change of
  another option does not send a refused password again.
- Each place that can connect MRP asks `mrp_allowed`. While it is false, the connect of the
  device leaves out the AirPlay endpoint, no MRP join starts, and no missing-protocol try runs
  for MRP. A connect with no endpoint left searches the network, and fails as not found when the
  Apple TV has no Companion service. The connects after a failed connect go on for Companion.
- A password error sets `refused` to what the connect sent. When MRP is then not allowed, the
  missing-protocol timer stops, the status stays `Connected`, and the actor sends
  `DeviceEvent::PasswordNeeded(true)`. The link sets the mark of the device, which the setup
  shows as `AirPlay password needed` (see [Setup pages](#setup-pages)). The event is not part of
  `DeviceEvent::Status`: the status does not change, and a second `Connected` status would start
  the connected hold of the link again.
- When the configuration has another password than the connect sent, the error is of an earlier
  password. The device is not marked, no line about the password is logged, and MRP is tried
  with the password of the configuration. The warning of a failed MRP join is still logged.
- The connect of the device keeps the MRP error also when Companion is slow or fails, so a
  password error is not lost. After a password error, the same connect sends no password again:
  its second call, after a search of the network, leaves out the AirPlay endpoint.
- The log names the case. Outside the MRP join it is one warning,
  `[<name>] MRP not connected, <case>: <error>.`, then the lost features and the advice. In the
  join it is the warning of a failed join and then, at info level, `[<name>] <case>. <advice>`.
  The cases are `AirPlay password needed` (the connect sent no password),
  `AirPlay password not accepted`, and
  `the Apple TV locked the AirPlay password check after wrong passwords`. A later connect that
  leaves out MRP logs only the line of a connection without MRP. No line has the password.
- `refused` is cleared in five places, and nowhere else:
  1. A Remote asks for the device (`Connect`, or the end of a standby that a command finds),
     only while `refused` holds "no password". The missing-protocol tries then start again, and
     the next password error stops them. This is how a device without a stored password finds
     out that the setting was turned off. A stored password that was not accepted is not sent
     again this way: a Remote asks many times a day.
  2. `UpdateConfig` with another pairing, address or ids. Values that a connect finds on the
     network do not count.
  3. MRP opens.
  4. `UpdateConfig` with another password.
  5. `DeviceMsg::PasswordStored`: the setup stored the same password again.

  A lost connection, a failed connect, a `Disconnect`, a search and a command that starts a
  connect do not clear it. Case 1 keeps the mark, so the device stays marked while the tries
  run. Cases 2 to 5 also clear the mark (`DeviceEvent::PasswordNeeded(false)`), also for a
  device that is not wanted.
- `refused` is kept only in the actor. A new actor tries MRP at its first connect, with the
  stored password if there is one: after a start of the driver, for a new device, when a setup or
  a restore starts a device without an actor, and after a panic.
- A stored password (cases 4 and 5) clears `refused` and the mark, and keeps the connection and
  the endpoints. `DeviceMsg::PasswordStored` changes no configuration. What follows depends on
  the device:

  | State of the device               | What happens                                           |
  |-----------------------------------|--------------------------------------------------------|
  | Connected without MRP, wanted     | a missing-protocol try at once, the waits from the start |
  | Connected without MRP, not wanted | no try; a try when it is wanted again while connected  |
  | MRP open                          | nothing; the next connect uses the password            |
  | A connect runs                    | the join or a try at its end uses the password         |
  | Not connected                     | nothing; the next connect uses the password            |

  A try that runs with the earlier password ends first; then a new try starts with the password
  of the configuration. Another password together with another pairing, address, ids or
  play/pause option connects again as each such change does, with the new password.
- Limits: one connect of the device can send a refused password two times, when Companion
  connects after its head start of 0.5 s and the MRP join sends the password again. A connect or
  a try that is stopped after it sent the password leaves no `refused` value, so the next connect
  sends the password again. Each start of the driver or of the device sends a stored password
  again.

### Home-only access

An access refusal is an MRP connect that fails because `Allow Access` in the AirPlay settings of
the Apple TV is `Only People Sharing This Home` (`ratv::Error::is_access_denied`). Companion
still connects with the pairing key. A new try does not help until the user changes the setting
([ADR 0037](adr/0037-home-only-access-is-not-an-error-state.md)).

- The actor keeps two values. `access_denied` is the rule: while it is set, `mrp_allowed` is
  false, so the connect of the device leaves out the AirPlay endpoint, no MRP join starts, and
  no missing-protocol try runs for MRP, as after a password error. `access_marked` is the last
  value that `DeviceEvent::AccessDenied` told the link.
- An access refusal (`access_refused`) sets `access_denied`, stops the missing-protocol timer and
  sends `DeviceEvent::AccessDenied(true)`. The status stays `Connected`. The link sets the mark
  of the device, which the setup shows as `Change Allow Access on the Apple TV` (see
  [Setup pages](#setup-pages)).
- The connect of the device keeps the MRP error also when Companion is slow or fails, as for a
  password error. Its second call, after a search of the network, leaves out the AirPlay
  endpoint.
- The log: outside the MRP join one warning,
  `[<name>] MRP not connected, the Apple TV allows only people of its home: <error>.`, then the
  lost features, `Change "Allow Access" in its AirPlay settings.` and
  `No more tries until the next connect or until a Remote asks for the device`. In the join it
  is the warning of a failed join and then, at info level,
  `[<name>] the Apple TV allows only people of its home.` and the same two sentences.
- `access_denied` is cleared, so that MRP is tried again, in these places:
  1. Each new connect of the device.
  2. A Remote asks for the device (`Connect`, or the end of a standby that a command finds). A
     connected device without MRP starts a missing-protocol try.
  3. `DeviceMsg::PasswordStored` and `UpdateConfig` with another password, so that the try of a
     stored password is not left out.
  4. `UpdateConfig` with another pairing, address or ids.
  5. MRP opens.

  Cases 1 to 3 keep the mark, so the device stays marked while the Apple TV refuses each try.
  Cases 4 and 5 also clear the mark (`DeviceEvent::AccessDenied(false)`). A password error
  clears the mark too. An access refusal does not clear the mark `AirPlay password needed`.
- Both values are kept only in the actor. A new actor tries MRP at its first connect.

## Entities

`src/entities/` builds the entities of one Apple TV. Each device has every entity of
`EntityKind::all()`: a media player, a remote, a voice assistant, the selects (`SelectKind`) and
the sensors (`SensorKind`).

Each kind module has `entity`, which builds the entity for the library.

- `mod.rs`: the entity kinds and ids (`<type>.<key>[.<suffix>]`, the key has 12 characters), and
  `change`. `AppleTvActor::emit` calls `change` for the entities that the `Dirty` flags touch. It
  gives a `Change`: an update of the library, or for the media player a `PlayerChange` for the
  position pre-filter.
- `media_player.rs`: entity with features, simple commands and stable media ids, `state`,
  `change`, and `parse`, which maps a command to an `Action`. `entity` lists the features of
  `FEATURES` that `MediaFeatures` turns on, in their order (ADR 0035). `MediaFeatures::next` reads
  the `Snapshot`: the volume features follow the volume control and the volume capabilities
  (`Snapshot::volume_capabilities`), `shuffle` and `repeat` follow the command list of the app. A
  volume value that is not known keeps its features, and an empty command list keeps `shuffle` and
  `repeat`. `change` leaves out an unknown volume or mute: the Remote keeps the last value. It also
  leaves out the mute while `Snapshot::mute_key` is true, see `Planner` below. While the Apple TV
  is off, `change` clears
  the media attributes (`PlayerChange::clear_media`): the Remote gets `null` for them. While it
  is on, a missing text is sent empty.
- `remote.rs`: entity with buttons and UI page, `state`, and `parse`, which gives a `RemoteRun`
  (actions, repeat, delay). The actor sends the whole list of actions `repeat` times (`plan` in
  `device/actor/run.rs`). The command names use the media player mapping: `named` parses a name
  with `MediaPlayerCommand::from_name` of the library and maps it with `parse`. The power button
  sends the `toggle` command of the entity. Limits of the driver: repeat 20 (`MAX_REPEAT`), delay 5
  s (`MAX_DELAY`), 200 presses in a sequence (`MAX_PRESSES`). The driver lowers a higher repeat or
  delay to its limit. The hold limit of 10 s is the limit of the library, which lowers a higher
  hold. A repeat of 4 is used as 1: the Remote sends 4 for a held button (`limit_repeat`).
- `select.rs`: options, current option, `update`, and `parse`, which gives a `SelectOp`.
  `device/commands.rs` uses `options`, `current` and `resolve` to find the option to set.
- `sensor.rs`: entity (binary for `IsLive` and `VolumeControl`) and `update`. Seven sensors show
  the current option of a select.
- `voice.rs`: entity with the audio format (`siri_audio`), and the state: `ON` with Siri, `OFF`
  when connected without Siri, else `UNAVAILABLE`.
- `command/mod.rs`: `EntityCommand::parse`, which the command handlers call. It calls the `parse`
  functions above and needs no device state. `Planner` in `device/commands.rs` turns each
  `Action` into calls with the device state. A mute toggle is a press of the Mute key while the
  volume capabilities of the Apple TV are known and lack the mute flag (`Snapshot::mute_key`),
  for example with HDMI-CEC audio. The Apple TV does not report the mute then, so the media
  player sends no `muted` (ADR 0032). While the Apple TV reports that it can change the volume,
  the media player then also does not list `mute` and `unmute` (ADR 0035).
  `Snapshot::update_volume` sets the flag from each volume update. It stays when the connection
  closes, like the volume values, and ends when MRP closes.
  A mute toggle without the flag, in the first second after the handle got its volume channel
  (`AppleTvActor::volume_due`), is a `Call::MuteToggle`: `Sender::exec` waits at most 1 s for
  the volume capabilities in the channel (`mute_key_after_wait`), logs the time, and then
  presses the Mute key or sets mute. `Action::ClearImageCache` has no call:
  `AppleTvActor::command` runs it when the command comes, also without a connection
  (`clear_image_cache` in `device/actor/artwork.rs`). `play_pause` is `Call::PlayPause`, the
  ratv call `AppleTv::play_pause`. With the device option `play_pause_key` (on by default),
  ratv presses the Play/Pause key when MRP reports no playback state, no title and no command:
  the key goes to the app on the screen. The actor gives the option to ratv at each connect
  (`client_options`), so a change of it connects again (`update_config`).

## Entity command

```mermaid
sequenceDiagram
    participant R as Remote
    participant L as ucr-integration
    participant H as Command handler
    participant D as AppleTvActor
    participant T as Apple TV (ratv)

    R->>L: entity_command
    L->>L: parse the parameters
    L->>H: command (lane of the device)
    H->>H: map to a RemoteRun (parse)
    H->>D: Command
    D->>D: check the queue limit, connect if needed
    D-->>H: Ok or error
    H-->>L: Ok or CommandError
    L-->>R: result
    Note over D,T: The command runs in the background,<br/>after the connect and the command before it.
    D->>T: request
    T-->>D: state change (watch channel or event)
    D->>L: DeviceEvent::Change per entity (through the link)
    L->>R: entity_change (subscribed Remotes not in standby)
```

- The library parses the parameters strictly. A number as text, a fraction where a whole number
  is needed, a value out of its range, an empty `sequence` and a `cycle` that is not a bool give
  `BAD_REQUEST`. A whole number such as `3.0` is accepted. An unknown entity gives `NOT_FOUND`.
  For the remote and the selects, an unknown command id gives `NOT_IMPLEMENTED` before the
  handler. The media player gets an unknown command id as a simple command.
- Without `UC_PRESS_AND_HOLD`, `stop_send` gives `NOT_IMPLEMENTED`: the library answers it for
  the media player, and the handler of the remote gets it from the library and answers it. With
  it, see the press-and-hold points below.
- The handler answers `NOT_IMPLEMENTED` for a command name that the driver does not know: an
  unknown simple command of the media player, or an unknown button name in `send_cmd` or
  `send_cmd_sequence`. The text is `Unknown command: ` and the name. A name with the prefix
  `remote.`, a name of a command that needs a parameter and that the Apple TV has a command for,
  and a sequence with too many presses give `BAD_REQUEST`.
- A known command id of the Integration API that the Apple TV has no command for, for example
  `digit_1`, a color key or `info`, is answered OK and logged at debug level
  (`Refusal::NoCommand` in `entities/mod.rs`): the user can do nothing about it. This holds for
  the media player, for a name in `send_cmd` or `send_cmd_sequence` (the whole command is then not
  run; an unknown name at any place in the sequence still gives `NOT_IMPLEMENTED`) and for the
  selects. A command of the library that the driver does not know counts as such a command, and
  so do the names `stop_send`, `send_cmd` and `send_cmd_sequence` in `send_cmd` or
  `send_cmd_sequence`.
- An error text of the driver starts with a capital letter and has no period at the end. An error
  text of a library is passed on as it is.
- The library runs the commands of the entities of one device one at a time, in their order (the
  lane of the device). A handler never waits for the end of a run or for a connect: it returns
  when the actor has accepted the command.
- The result tells only that the command was accepted. Errors after the result are only logged.
- Commands run one after the other. A command that waits longer than 10 s for the connect or for
  the command before it is not sent. At most 8 commands wait for the connect or for the command
  before them; a further command is dropped, answered OK and logged as a warning, so the Remote
  shows no error for a press that the user can send again. The end of a fast forward or rewind
  hold is never refused.
- A command for an Apple TV that is not connected starts a connect, and its run waits for it in
  the background. After a pairing error no connect starts, and the command gets the pairing
  error. A command that is not supported keeps its error.
- A long remote run is a `send_cmd` or a `send_cmd_sequence` with more than one press or a
  hold. A new command for the device ends the long runs that run or wait (`stop_runs`). The new
  command then runs. A single command always runs to its end. A voice session does not end a
  run.
- A `Disconnect` ends the long runs too, so a sequence sends nothing while the Remote sleeps.
  They stay ended when a `Connect` in the disconnect wait keeps the connection. A lost
  connection does not end them: a long run of which nothing was sent is sent once more after
  the reconnect. A standby that the link finds together with its end (`StandbyEnded`, see
  [Connection in the library](#connection-in-the-library)) ends only the long runs that send.
  The run of the press that woke the Remote starts after it, and is sent in full.
- A command that the library, the handler or the device actor refuses is answered at once,
  before a connect starts, and does not end a run.
- A skip while the item is paused is sent as a seek to the position plus or minus the interval,
  at least 0 and at most a known length (ADR 0017): after a pause some apps drop the first skip
  and show no new position for fast skips after it, but a seek moves. ratv does this in
  `AppleTv::skip` (`ClientOptions::seek_skips_while_paused`, on by default; the driver keeps the
  default). It also builds fast skips on the last seek target,
  because the Apple TV reports a seek up to about 1 s later; a `SEEK` or chapter select of the
  driver while paused counts as such a seek. While playing, in apps that ratv keeps on the skip,
  and when ratv cannot seek (no position, no seek command or no MRP), the skip is sent as a skip.
  A fast forward or rewind that ratv sends as a skip follows the same rule.
- Press-and-hold is off by default. `UC_PRESS_AND_HOLD` (`1` or `true`), read once at the start,
  turns it on: the remote entity and the media player then have the feature `press_and_hold`, and
  the library sends a held button as one hold and, when the hold ends for any reason, one release.
  For the remote entity, a `stop_send` while nothing is held is a stop. The handler of the remote
  entity sends the three to the device actor. The handler of the media player sends the hold and
  the release. Both use one message type.
- The media player holds a simple command or a command without parameters, not `on`, `off` and
  `toggle`, and only when `press: true` is the only parameter. Each other request is a tap. A
  held command is mapped as its tap, with the same refusal. The actor runs it as a run of the
  remote entity. A hold of one entity ends a hold of the other entity of the device. The library
  answers a `stop_send` of the media player that matches no hold with OK: the handler gets
  nothing, and no run is stopped.
- The hold kind comes from the action of the command. Fast forward and rewind begin at the hold,
  and the release sends the end after the begin. Volume up, volume down and the skips repeat
  until the release. The cursor keys, Select, Back, Home and the key of `PLAY_PAUSE_KEY` go down
  at the hold and up at the release. Each other command runs once, as a tap, and its release does
  nothing.
- The run of a key hold sends its calls once: the key down is the last one (`key_down` of
  ratv). A stop does not end these calls. Then the run waits and keeps the command lock and the
  held key. The release, a `Disconnect`, a new command for the device, a stop and a close of the
  connection end the wait (`stop_runs`), and so does a `StandbyEnded` after the start of the run
  (`stop_sends`): the run sends the key up over the protocol of the key down and then frees the
  command lock, so the next command runs after the key up. After a release that came before the
  key down was sent, the key up follows the key down at once. A failed key up ends the run as an
  error. When the run is dropped, ratv queues the key up.
- The run of a repeat hold first sends its calls once. This first pass runs like a tap: a stop
  does not end it. Then the run sends its last call again and again, with a pause before each
  time, and keeps the command lock. The release, a `Disconnect`, a new command for the device, a
  stop and a close of the connection end this repeat phase (`stop_runs`), and so does a
  `StandbyEnded` after the start of the run (`stop_sends`). A failed call ends it too.
- The hold of the button that woke the Remote reaches the actor after the `StandbyEnded` of its
  wake, see [Connection in the library](#connection-in-the-library). Its run starts after that
  message and is kept until the release.
- A stop ends the long runs that run or wait, and is answered OK also when nothing runs.
- Each exit of a kept hold goes through one method (`end_hold`), and its doc lists them: the
  release (also before a new hold), a `Disconnect` while connected, a `StandbyEnded` when the run
  of the hold has started (a hold whose begin waits, or whose run waits to be sent once more,
  stays kept), a close of the connection (lost, a failed connect, a `Disconnect` while a connect
  runs, a reconnect for a new configuration), the close at a failed connect that the driver
  retries at once because a Remote asked for the device while it ran (only when the run of the
  hold has started), and the stop of the actor (device removed, the driver stops, or its
  link panicked; the device manager sends `Stop` in each case). The points below describe each
  exit. The state of the holds (the kept hold, the hold whose run started, the hold ids, the lost
  ends and the count of the waiting commands) is one type without IO (`HoldBook` in
  `device/actor/holds.rs`), tested with property tests. The actor gives it the inputs and runs
  what it gives back.
- At a `Disconnect` while connected (for example at standby), the actor ends a kept hold as a
  release does, before it waits for the command lock, while the connection is still open. The
  library sends its release on another path, and it can come after the close. The end of a fast
  forward or rewind waits for the lock before the wait of the `Disconnect`. A later release
  finds nothing to end.
- Without its end, the Apple TV goes on with a fast forward or rewind. So the end of a seek
  hold goes out as a lost end (see below), which is never skipped and never turns the Apple TV
  on. At the release, the end first waits behind the begin (`queue_seek_end`): it waits for the
  connect and the command lock as a command does, and only then goes into the set of lost
  ends, which is sent at once. So no command and no connect sends the end before the begin. As the
  planner does for a tap of the end command, this clears the active seek when it is the same one.
  This also covers a release that comes just before a `Disconnect`, while another run holds the
  command lock. When the begin was not sent, the end does nothing on the device. A tap of the
  end command is a normal command and turns the Apple TV on.
- When the connection closes, the actor forgets the hold. The begin of a hold that was not sent by
  then is not sent on a later connection. The close at a failed connect that the driver retries at
  once is not such a close while the run of the kept hold has not started: the hold stays kept, its
  begin waits on and is sent after the next connect, and its seek end stays behind the begin. The
  end of a kept fast forward or rewind goes into the set of lost ends (see below), and so does each
  end that still waits behind its begin. The run of a held key is stopped and sends the key up.
  After a lost connection the key up fails, which gives one line in the log. At a reconnect for a
  new configuration, the run still has the old connection: the key up is sent on it, and the
  connection closes after the run.
- At the stop of the actor, its runs are dropped, also runs that wait, and no later connection
  comes. With a connection, the actor sends the lost ends, with the end of a kept key hold or seek
  hold and each seek end that waits behind its begin, once in a task of its own. It also sends the
  ends that the run with the command lock may be sending (`sending`): the stop drops that run, for
  example the run of a key hold that the release of the library stopped just before, and that has
  not sent its key up yet. An extra end does nothing on the device. That task keeps the connection
  open until it ends. Each call has the timeout of ratv, and the result is only logged. At the
  driver stop, the stop waits for this task, for at most 1 s in all. Without a connection, the
  lost ends are not sent at the stop and are lost when the driver stops.
- A key whose key up may not have reached the Apple TV stays down there, also after a reconnect, and
  key presses of other clients do not end it. Only a key up from the same pairing ends it. A fast
  forward or rewind can also go on after the connection is gone. So the actor keeps these ends in a
  set of lost ends (in `HoldBook`): the key at a close with a key hold kept, and when the run of a
  key hold fails after it may have sent the key down; the seek end at the release, after the begin,
  and at a close with a seek hold kept. The close at a failed connect that the driver retries at
  once adds no end while the run of the kept hold has not started. The next command sends each lost
  end (key up, end of fast forward, end of rewind) before its own calls, in a fixed order. At a
  connect the actor also waits for the command lock and sends them, for when no command comes. After
  an end that worked, it is forgotten. An extra key up or seek end does nothing on the device. The
  lost ends go out under the command lock before the next command. A send of lost ends stops after
  the first call that times out, and keeps the ends after it unsent for the next command or connect.
  A command waits at most one request timeout for its own send of lost ends. The first command after
  a connect can also wait for the send at the connect. A timeout of a lost end counts toward the
  reconnect after 3 timeouts, as a timeout of a command does, while the connection is the same.
- In standby, the key up of `Menu` or `Home` wakes the Apple TV, also without its key down. The key
  ups of the other keys and the seek ends do not. So while Companion reports standby, these two ends
  stay in the set and the other ends go out as usual (`WakeEnds`, applied in each take of lost ends
  for a send, a run or the stop). The rule takes the power state only from the current Companion
  connection: a state of an older connection counts as unknown. Each change of its inputs goes
  through one method (`with_wake_rule`): when the change ends the hold, the actor sends the held
  ends under the command lock. Two changes do not: a new Companion connection at a connect, which
  sends the lost ends itself, and a close, which has no connection to send them on. A power-on
  command holds the lock, so the held ends go out after its calls. While the power state of the
  current Companion connection is still being read (`power_pending`, for example right after a
  connect), the two ends are held too, also when the send at the connect comes first. When the read
  ends without standby, they go out. When the current Companion connection has not reported a power
  state after the read, the ends go out: the read failed, or there is no Companion (MRP only, or
  Companion was lost), so the state can stay unknown, and a key that stays down on an awake Apple TV
  is worse than a wake. So the hold during the read always ends: with the answer, with an
  attention event, with the last failed try, with the loss of Companion, or with a new Companion
  connection. At the stop of the actor, held ends are not sent and are lost. In standby the
  Apple TV refuses the end of a fast forward or rewind, so that end is cleared.
- One rule (`may_go_on`) decides for all paths whether a key can still be down or a seek can
  still run: after an error of the run of a key hold that may have sent the key down, and of a
  lost end. The end is kept after an error after which it may not have reached the Apple TV:
  not sent, connection closed, not connected, timeout or no answer. It is not kept after a
  refusal: the Apple TV answered with an error, or said that it cannot run the command. Sending
  it again would give the same answer.
- All adds to the set, except the ones at a close, at a stop and of a seek end after its begin,
  go through one method (`keep_lost_ends`).
  When a reconnect came while the run that adds the ends was on the old connection, that
  connect may have found the set without them. So the method then sends them at once. On the
  same connection it does not, so an end that fails does not repeat without end.
- Over MRP, ratv gives `Ok` for the release of a key hold when it is only queued. After a silent
  loss of the connection, the key is then not kept and can stay down after the reconnect. ratv
  sends keys over Companion when it is open, so this happens only without Companion. The key
  up of a lost end has the same limit.
- The key up takes the protocol that is open at that time, and the key down took the route of
  `key_down`. When after a reconnect only the other protocol is open, it is not known if tvOS
  ends the key.
- Each device has one command lock (`cmd_lock`). A command takes it at once when the device is
  connected, no other command waits and no command runs. Else it waits for the connect and then
  for the lock, in the order of the commands. A long run holds the lock to its end. A new
  command ends its wait or its run and frees the lock. A stopped run releases held keys.
- The calls of a command are planned when it has the lock, so a toggle sees the result of the
  command before it.
- A command that waits is not sent after a `Disconnect` or a reconnect for a new configuration.
  A command that took the lock while connected counts as running: the `Disconnect` waits for it,
  up to 2 s. A long run does not get this wait: the `Disconnect` ends it. A `StandbyEnded` keeps
  each command, long run and hold begin that waits.
- When nothing of a command was sent when it ran (no connection, or the first call failed
  before it was sent), it keeps the lock, waits 200 ms (`SEND_AGAIN_DELAY`), waits for a new
  connect and is sent once more. This happens only when a new connection can help, the device
  is wanted and less than 10 s (`COMMAND_MAX_WAIT`) have passed since the command came. The run
  of a repeat or key hold that a `StandbyEnded` ended while it ran is not sent once more: no
  stop would end its repeat or its held key. A later stop changes this: the run is then sent
  once more, and its phase ends at once.
- A key press that fails because the connection has closed counts as not sent: ratv queues
  the key down and the key up of a press together, over Companion and over MRP, so the Apple TV
  gets both or neither (`Call::unsent_when_closed` in `device/commands.rs`).
- Shuffle and repeat that the app does not list, for example while a radio station plays, are
  accepted. The media player does not list them then (ADR 0035), but an activity can still send
  them. ratv does not send them, and the driver logs the reason at info level. When nothing
  plays after Home, there is no list: the command is accepted and the error is only logged.

## Siri voice

```mermaid
sequenceDiagram
    participant R as Remote
    participant L as ucr-integration
    participant V as Voice handler
    participant D as AppleTvActor
    participant T as Apple TV (ratv)

    R->>L: entity_command voice_start (session_id)
    L-->>R: result
    L->>V: session (VoiceSession)
    V->>D: VoiceStart (token, event channel, end of the session)
    D-->>V: answer
    D->>T: start Siri
    D->>V: Ready with the audio queue (event channel)
    V->>L: ready()
    L->>R: assistant_event Ready
    R->>L: binary VoiceData
    L->>V: next_chunk()
    V->>D: chunk (audio queue)
    D->>T: audio
    R->>L: binary VoiceEnd
    L->>V: end of the audio
    V->>D: drops the sender of the audio queue
    D->>T: finish
    D->>V: End: Ok or error (event channel)
    V-->>L: Ok or VoiceError
    L->>R: assistant_event Finished or Error
```

- The library answers `voice_start` at once and decodes the binary messages. An error of the
  actor, for example no connection or a pairing that is not valid, comes as an assistant `Error`
  event.
- The audio must be PCM, 16 bit signed, mono, 16 kHz (`siri_audio`, `VOICE_SAMPLE_RATE`). The
  voice handler ends a session with another format with an audio error (`invalid_audio`).
- Each session has a token (`VoiceToken`), unique in the driver. The actor knows a session only
  by its token, and sends its events on the channel of the session (`SiriEvent`).
- The handler calls `ready()` only after the actor has sent the Siri start to the Apple TV, or
  has found the Apple TV asleep at that start (`SiriEvent::Ready`). The Remote sends audio after
  `Ready`, and the audio queue of the library holds only 64 chunks. An empty chunk from the
  Remote is skipped.
- Over Companion, ratv returns from the Siri start without the answer of the Apple TV, so `Ready`
  can come before that answer. A start that failed shows as an error of the next `push_pcm` or
  `finish`. An error while no audio chunk was sent is an error of the start (`audio_error`,
  `start_result`): a closed connection gives the error `SIRI_CLOSED`, other errors keep their
  text. After a chunk was sent, each error keeps its text. After an error of `push_pcm` the
  session does not call `finish`: ratv releases Siri when it is dropped.
- `Ready` (`SiriEvent::Ready`) holds the sender of the audio queue of the session. The handler
  puts each chunk in the queue and waits while it is full. Dropping the sender ends the audio.
  The queue closes when the session ends on the actor, and the end event follows.
- A drop guard (`SiriGuard`) sends `VoiceAbort` when the handler ends before the end event of the
  actor: at an abort, at an error, and when the library drops the handler (session timeout, or
  5 s after an abort). So the actor always ends Siri. The library aborts the sessions of a Remote
  that disconnects.
- The library runs one session per voice entity. A new session of the same Remote replaces the
  running one, which is aborted. Another Remote gets an error while a session runs.
- Siri shows its answer on the TV. No text or speech goes back to the Remote.
- The actor has one session (`siri`). A new `VoiceStart` that is accepted replaces it: a replaced
  session that has not started Siri does not start it. The actor keeps the flags of each session
  whose future runs (`siri_running`), so a `VoiceAbort` also finds a session that it let go of
  (replaced or closed connection). An aborted session does not start Siri, or it ends
  Siri with `finish` before the next audio chunk. Each session sends one end event. `VoiceStart`
  starts a connect if needed. When no connect runs, it needs a connection with the protocol of the
  Siri mode (`siri_available`), else it fails at once.
- The Siri mode is a setting of each device (`SiriMode`): `Auto` uses ratv `start_siri`, `Mrp`
  uses MRP only. A new mode reaches the actor with `UpdateConfig`. The session waits for the
  connect and the MRP join as described in Device connection.
- A Siri start over Companion fails with `Error::SiriAsleep` when the Apple TV sleeps. The session
  (`start_awake`) then wakes the Apple TV with `turn_on`, waits for a power state that is on and
  starts Siri one more time. The wake and the wait take at most 25 s together (`SIRI_WAKE_WAIT`).
  tvOS can ignore a Wake key, so ratv presses it again every 10 s while the Apple TV still reads
  asleep, at most 3 times, after `turn_on` has returned. A `turn_on` that is dropped before it
  returns starts no such presses. It returns after at most 6 s and one key press, long before
  the 25 s end, so the driver puts no shorter time limit around it. The 25 s cover one more Wake
  key. The wait also ends 2 s (`SIRI_WAKE_MARGIN`) before the end of the voice session
  (`wake_limit`): the handler gives the time limit of the session to `VoiceStart`, and the Remote
  sends 15 s. So the Remote gets the error of the driver and not the timeout of the library. An
  Apple TV that is not awake in time, or that is asleep again at that start, gives the error
  `SIRI_NOT_AWAKE`.
- `Ready` comes before the wake (`run_siri`), so the Remote records while the Apple TV wakes.
  The audio queue of the session (256 chunks, `SIRI_QUEUE`) keeps that audio, and `relay_audio`
  sends it after the second start, in its order. ratv sends Siri audio over Companion at the
  pace of speech, so Siri hears the question late by the time of the wake. An end of the audio
  during the wake does not end the wake. When the Apple TV is awake and the audio has ended
  with no chunk, Siri is not started (`SiriRun::NoAudio`). A session that ends before the
  second start drops the audio that it kept.
- The actor tells the session each power state and a lost Companion (`siri_power_changed`). An
  unknown power state does not count as awake. An abort, a new session and a close of the
  connection end the wait, and the session does not start Siri. A close, also of Companion
  alone, gives the error `SIRI_CLOSED`.
- ratv allows one Siri session. A session waits up to 15 s (`SIRI_WAIT`) for the one before to
  end (`siri_lock`). Up to 256 chunks (`SIRI_QUEUE`) wait to be sent to Siri. No chunk is
  dropped when the queue is full: the handler waits, and the audio queue of the library fills.
  When that one is full too, the library ends the session with an error.
- Siri ends at the end of the audio, when no audio comes for 10 s (`SIRI_AUDIO_TIMEOUT`), when the
  Apple TV stops listening (over Companion), when a Menu key press that the driver sent over
  Companion ended Siri, or when the session is replaced or aborted. Until the abort of a replaced
  session arrives (`SiriGuard` sends `VoiceAbort`), the session sends the audio in its queue. Then
  it drops the audio that still waits there. A session without audio gives the error
  `No audio from the Remote`, unless it was replaced or aborted.
- Over Companion the Apple TV tells when it stops listening (`Event::SiriEndpoint`). The actor
  passes the signal to each session whose future runs (`siri_endpoint`). When an audio chunk of
  the session was sent, the session drops the audio that waits in its queue and ends Siri with
  `finish`, and the Remote gets `Finished`. A signal before the first chunk is ignored: it can be
  a late signal of the session before. A session over MRP does not end at the signal.
- A close for a `Disconnect` or a reconnect for a new configuration during the wait before the
  start, and a close of the connection while Siri starts or before the first audio chunk was sent,
  give the error `SIRI_CLOSED`. The actor counts the closes before the start in `closes`. A
  `Disconnect` whose wait a `Connect` ends keeps the connection, and the session goes on. A close
  keeps a session that waits for the connect. When a failed connect is retried at once, the session
  goes on with the next connect. A reconnect at once in the MRP join ends it with the text of a
  missing connection. Commands read another count, `disconnects`, that each `Disconnect` raises when
  it comes: a command that waits behind another one at a standby is not sent. A `StandbyEnded`
  raises neither count: it closes nothing, and a voice start or a command that waits goes on. A
  pairing error gives `PAIRING_INVALID`.

## Browse

- `browse_media` works only for the media player entity. The library runs each browse on a task
  of its own, so it has no order with the commands. The actor answers from its `Snapshot`
  (`device/browse.rs`), with no request to the Apple TV.
- The root `Apple TV` has two folders: `Apps` (the app list) and `Up Next` (the queue of now
  playing). Up Next items without an id are left out. Another `media_id` gives `NotFound`.
- The library checks the paging: page 0 or a page size of 0 gives an error, and a page size above
  100 is used as 100.
- `search_media` is not supported.
- `play_media` is a media player command and runs in the command queue. `queue:<id>` plays the
  Up Next item at its index (`Call::PlayQueueItem`). `app:<bundle id>`, or a bundle id without
  the prefix, launches the app (`Call::LaunchApp`). With a known app list, a bundle id that is
  not in it is `NotFound` and nothing is sent. The actor then reads the app list again, at most
  once in 10 s (`MISSING_APP_INTERVAL`), so a later command finds an app that was installed
  after the last read. The media player says that these ids are stable (`with_stable_ids` in
  `entities/media_player.rs`).

## State changes

- ratv reports changes through watch channels and events. `AppleTvActor` updates its `Snapshot`
  and marks what changed with `Dirty` flags. `emit` builds the changes of the entities that the
  flags touch (`entities::change`) and sends one `DeviceEvent::Change` per entity, in a row.
- At each call, also when no flag is set, `emit` first runs `MediaFeatures::next`. When the
  features differ from the shown ones, it sends `DeviceEvent::MediaPlayer` with the new media
  player definition before the changes of that update, and logs the features at info level. It
  writes the shown features to a cell of the device (`Rc<Cell<MediaFeatures>>`), which the manager
  makes in `add_entities` with all features and keeps in `Device`. The manager never reads it. A
  new actor, for example after a panic, starts with the features of the cell.
- After `add_entities`, the actor is the only sender of the media player definition. It sends one
  at its start and one at each new name (`set_config`), with its configuration and the shown
  features. The manager's `redefine` leaves out the media player.
- The link gives `DeviceEvent::MediaPlayer` to `EntityHandle::redefine`. The library keeps the
  attributes and the subscriptions, tells the Remotes that support it, and sends nothing for a
  definition that is equal to the one the entity has. A definition does not end the
  `CONNECTED_HOLD` wait.
- After the power state at each new Companion connection, and then every 5 minutes
  (`POLL_INTERVAL`), the actor reads the accounts while Companion is open. It reads the apps only
  when the last read is 270 s old or older (`poll_due`). The AirPlay scan runs at each connect
  and each poll, with the same 270 s rule, only while MRP is open and no scan runs.
- The actor reads the state again at a `Connect` while it is connected, and when the Apple TV
  wakes from a sleep seen on the same Companion connection.
- The Apple TV can keep the media controls of a paused app whose item it no longer has, and it
  sends no change for that. So the actor also reads the state again when the screen settles
  (1.5 s after the last screen event, `SCREEN_SETTLE`), an item shows that does not play, the
  Apple TV did not report that it sleeps, and the Home Screen check did not clear it (`settled` in
  `actor/playing.rs`). A Home press that the driver sent starts the same wait.
- The link sends the changes of each entity to the library (`EntityHandle::update`). The changes
  of the media player first go through the position pre-filter (`PositionFilter::apply` in
  `driver/position.rs`).
- The library keeps the last attributes of each entity and sends only the changed ones as
  `entity_change`, to the Remotes that subscribed to the entity and are not in standby. For a
  Remote in standby, it keeps which subscribed entities changed, and sends their state when the
  Remote wakes (`exit_standby`, `connect`, or a request in standby).
- The library answers `get_entity_states` at once, with the subscribed entities. After the Remote
  read the entity states once, a new subscription sends the state of each newly subscribed
  entity. Lists of entities and entity states are in entity id order.
- The Remote keeps counting from the last position and `media_position_updated_at` while playing
  with a length (`media_duration` above 0), also in standby. The actor sends the position in
  whole seconds, rounded down. While playing, its time is the time at which the Apple TV was at
  that second, so values in the same second give the same pair. A new item also makes the actor
  send the position, also when no position field changed.
- The pre-filter keeps the last pair that was sent, and the last known state and length. It always
  leaves out a pair equal to the sent pair (same position and same time), also with a new state or
  length: the Remote has that pair. A new state or length sends each other pair, so that the
  Remote keeps counting from a current time. With the same state and length (or left out), it
  also leaves out a position that gives the Remote nothing new (`same_position`):
  - Playing with a length (the Remote keeps counting): a pair with the same start (time minus
    position, up to 1 ms apart) as the sent pair.
  - Not playing, or playing with a length of 0 or no length (live content): the same position,
    with or without a time. While playing, also a pair with the same start.
- A clear of the media (`MediaPlayerUpdate::clear_media`) goes first in the update, so the state
  of the same change is kept. The pre-filter then forgets the sent pair and the length: the next
  pair is sent, also with the same start.
- A pair that the pre-filter sends gets the time of now if it has no time: the start check needs
  a time, and the library adds a time only when the position or the state changed.
- The pre-filter gives the pair to the library with `MediaPlayerUpdate::position_at`. The library
  sends the time in UTC with milliseconds, cut off, such as `2026-12-11T10:00:00.250Z`.
- The library keeps the pair as it was sent and does not move its position forward. It sends that
  pair each time it sends the kept state (the answer of `get_entity_states`, a new subscription,
  the missed changes). After its wake the Remote can show that old pair as the current position.
  So the link forgets the sent pair at each wake (`Wanted::woken`) and at each `Connected`
  (`PositionFilter::forget_pair`): the next pair of the actor then reaches the Remotes.
