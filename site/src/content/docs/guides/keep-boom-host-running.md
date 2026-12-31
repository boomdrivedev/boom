---
title: Keep boom host running
description: How launchd or systemd starts boom's server and keeps it up, so that one server runs on a computer and nobody ends an older one by hand.
sidebar:
  order: 5
---

`boom host` is boom's server on a computer. It keeps the ledgers open and
syncs them. A command that writes has launchd or systemd start it where none
runs, and so does one that reads and had an older server end. It then ends after ten minutes with nothing to do. It belongs to the
computer: it goes on when the shell or the agent that ran the command ends.

To keep one up all the time, let the computer's service manager run this one
line:

```sh
boom host --managed
```

It takes the place of a server that a command started, once that one has
finished its work, and it does not end for being idle.

A service gets none of your shell's variables. If you set `XDG_CONFIG_HOME` or
`XDG_DATA_HOME`, name both folders, so that the server reads the ones that your
commands read:

```sh
boom host --managed --store <data>/boom --accounts <config>/flume/accounts
```

Name the path that your
installer replaces, so that the next start runs the new boom.

boom tells the service manager by its exit code what to do next. It exits 0
only where a newer boom has run on the computer, and the older service is not
to start again. It exits with another code each other time, 75 after a run that
ended.

## With launchd

Set `SuccessfulExit` to false under `KeepAlive`, which starts boom again unless
it exited 0. With `KeepAlive` set to true, launchd starts an older boom again
and again.

```xml
<!-- ~/Library/LaunchAgents/dev.boomdrive.boom.host.plist -->
<plist version="1.0">
<dict>
  <key>Label</key>
  <string>dev.boomdrive.boom.host</string>
  <key>ProgramArguments</key>
  <array>
    <string>/usr/local/bin/boom</string>
    <string>host</string>
    <string>--managed</string>
  </array>
  <key>RunAtLoad</key>
  <true/>
  <key>KeepAlive</key>
  <dict>
    <key>SuccessfulExit</key>
    <false/>
  </dict>
</dict>
</plist>
```

boom writes its log on its standard error. Set `StandardErrorPath` to keep it.

## With systemd

Set `Restart=on-failure`, which starts boom again unless it exited 0. The two
lines on 75 keep a stop of the service from counting as a failure:

```ini
# ~/.config/systemd/user/boom.service
[Service]
ExecStart=/usr/local/bin/boom host --managed
Restart=on-failure
RestartForceExitStatus=75
SuccessExitStatus=75
RestartSec=1

[Install]
WantedBy=default.target
```

The log is in the journal: `journalctl --user -u boom`.

## In a sandbox

A sandbox can keep a command from the socket of `boom host`, or from launchd
and systemd. boom then starts no server. It says `boom starts no boom host`
with the reason, and a write still lands in the ledger on this computer. The
next `boom host` syncs it. A command that finds the ledger held by a server that
it cannot reach stops at once and says so. To have one run, start `boom host` outside of the
sandbox, or run a command that writes there.

## Over SSH on a Mac

With nobody signed in at the screen, launchd starts the server where the
keychain may not open, so it cannot sign in to the cloud. The command says so.
Such a server stays up while an entry waits to be sent, also after you sign in.
End it then with the `launchctl bootout` line that the command gave, and the
next command that writes starts another.

## Go back to an older boom

Take `--managed` out of the service first where the older boom does not know
it, since that boom stops at the unknown option and is started again and again.

## What you may see in the log

- **`woken by boom, given HOME, PATH`**: a command had the server started. The
  line names each variable that the server was given, and no value.
- **`started no resident`**: the service manager did not start the server, with
  its reason.
- **`waits for process 4242, boom host 0.48.1, to end`**: another server runs
  and has not ended when asked. boom never ends it by force. It takes its place
  once that one ends, which is ten minutes after its last command.
- **`leads nothing and ends`**: a newer boom has run on this computer. Update
  the service to it, and start the service again.
