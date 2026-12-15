# Hive scripts

`script` contains explicit operator utilities. It never runs as part of the
application server.

## Synthetic tournament QA fixtures

Run fixtures from the checkout's `hive-run <instance> shell`. The confirmation
and connected database must match its development database: `hive-local` for
`hive`, or `hive-<instance>` for a managed worktree. Other checkouts, test databases,
and seed templates are refused. The command checks the runtime Git checkout and
`hive-run`'s selected development database (`HIVE_WORKTREE_DB`). Managed databases
must also carry that checkout's `dev` ownership marker; recreated or unmarked
databases are refused. Use the current worktree commands from
[worktree setup](worktree/README.md#setup), then reopen any older instance shell
that lacks the selection variables. Reopening a shell does not add a missing
ownership marker. For an unmarked legacy development database, verify its identity
and ownership first, then execute the exact `COMMENT ON DATABASE` statement printed
by the refusal in `psql "$DATABASE_URL"` inside the selected instance shell. This
preserves its data. A conflicting marker must not be overwritten; `--refresh`
replaces data and is not needed just to assign missing ownership.

Main checkouts with separate Git metadata are supported. Linked worktrees require
Git's worktree list to identify the real main checkout; layouts that report its
metadata directory instead are refused with a specific diagnostic.

Printed links use the direct `LEPTOS_SITE_ADDR` exported for every instance, so they
work while Caddy is stopped. Wildcard bind hosts become `localhost` in printed links.
Without that address, a nonempty `APP_ORIGIN` is used, falling back to
`http://localhost:3000`. `.env` is loaded before resolving these settings.
Use `--app-url` to override the link base (for example, with a shared device URL).

```sh
SHELL=/bin/bash hive-run hive shell

cargo run -p script -- synthetic-tournaments seed \
  --confirm-database-name hive-local

# Reproduce a useful randomized cohort exactly:
cargo run -p script -- synthetic-tournaments seed \
  --confirm-database-name hive-local --seed 123456

cargo run -p script -- synthetic-tournaments arm-due \
  --confirm-database-name hive-local

cargo run -p script -- synthetic-tournaments cleanup \
  --confirm-database-name hive-local
```

For a managed worktree named `example` (exit any current instance shell first):

```sh
SHELL=/bin/bash hive-run example shell
cargo run -p script -- synthetic-tournaments seed \
  --confirm-database-name hive-example
```

Seed creates 162 QA accounts (one organizer, 160 players, and one dedicated
account-deletion test player), all with the
password `hivegame`, and a bounded, deterministic matrix of 24 recognizable
`QA ...` scenarios through tournament services. It prints the reproduction
seed, QA accounts, shared password, tournament IDs/URLs, expected states, and
manual checks. The matrix includes
at least one unstarted, ongoing, and finished fixture for every tournament
format. Large fixtures include maximum-size elimination brackets, a 160-player
Swiss, a 120-player Arena scheduled roughly a year ahead, a maximum-density
finished Round Robin, and varied realtime and correspondence clocks. Live
fixtures have
completed history plus a mixed active frontier rather than stopping at their
opening round. Elimination releases ready matches independently of unrelated
matches, and its started fixtures use custom player placement. Round Robin and
Swiss exercise optional seed tiebreaks; Double Swiss uses the opposite score as
a tiebreak. Finished Swiss fixtures must materialize and resolve
every configured round or the seed transaction fails. The printed seed keeps
participant selection, clocks, pairings, and result details reproducible while
field sizes and lifecycle coverage remain stable. Every generated account starts
with `zz_qa_t_`. If that account namespace is already in use, seed refuses to
run until cleanup succeeds.

The undersubscribed scheduled fixture is initially set to become due 65 seconds
after seed starts. Open its printed URL immediately to observe the future-start
boundary, the due waiting state, and the worker clearing only `starts_at` on its
following sweep. If that transition has already completed, keep the page open
and run `arm-due`; it schedules the same organizer-owned, still-unstarted,
still-undersubscribed fixture 65 seconds ahead for another observation.

Seed, `arm-due`, and cleanup share a transaction advisory lock. Conflict
checking happens under that lock, so overlapping operator commands serialize
instead of reporting a stale cleanup or an incidental uniqueness failure.

The final 33-player bracket review fixture has two organizers and a pending
organizer invitation. Its 15-minute setup belongs to `zz_qa_t_organizer`. Use
`zz_qa_t_delete_test` to check account deletion during setup; that account
participates only in this fixture. After expiry, use Start to open a fresh setup.

Cleanup captures account and tournament IDs registered when seeding in the
operator-only `synthetic_tournament_qa` schema. Those IDs survive account
anonymization and organizer changes. Before deleting anything, cleanup refuses
if a QA account participates in or organizes a tournament outside that cohort.
Shared series are also protected. Resolve those memberships deliberately before
retrying; inviting a QA account never makes a real tournament a cleanup target.

The successful path removes the captured tournament structures, tournament and
casual Games involving the QA accounts, challenges, schedules, chat and email
rows, account preferences/devices/ratings/blocks, and the QA accounts in one
transaction. It verifies that no captured account or reference remains before
committing. Unrelated rows are preserved; cleanup does not truncate permanent
tables, run migrations, or reset the database.

# Blue-Green Deployment

Two systemd instances, `hive@blue` (127.0.0.1:3000) and `hive@green` (127.0.0.1:3001), sit
behind nginx. Each runs an immutable release from `releases/<sha>/`; `bin/blue` and
`bin/green` are symlinks to the release they run. A deploy builds a new release, migrates,
starts it on the idle slot, verifies it, flips nginx, then stops the old slot.

## Daily use

As `drone` (`sudo su - drone`), in `/home/drone/hive`:

```bash
scripts/deploy.sh     # ship the branch; ends with "OK: <slot> is live ... smoke passed"
scripts/rollback.sh   # back to the previous release (from the second deploy on)
scripts/status.sh     # what is live right now
```

Run it inside tmux (a dropped SSH session kills a deploy midway). You never pick blue or
green; the scripts do. Only one deploy or rollback runs at a time.
If a script refuses or ends in FAIL, paste its output (and `scripts/status.sh`) in chat
before touching anything. Every migration must keep the previous release working.

| File                                  | Purpose / installs to                              |
| ------------------------------------- | -------------------------------------------------- |
| `deploy.sh`, `rollback.sh`, `lib.sh`  | deploys, run from the checkout as `drone`          |
| `status.sh`, `preflight.sh`, `smoke.sh` | read-only checks, paste their output when asking for help |
| `run-hydra.sh`, `run-busybee.sh`, `tmux-session.sh` | on-box services in drone's tmux      |
| `systemd/hive@.service`               | `/etc/systemd/system/hive@.service`                |
| `systemd/{common,blue,green}.env`     | `/etc/hive/`                                       |
| `sudoers/hive-deploy`                 | `/etc/sudoers.d/hive-deploy`                       |
| `sbin/hive-upstream`                  | `/usr/local/sbin/hive-upstream` (root 0755): the only way `drone` switches nginx |
| `nginx/sites-enabled-default.example` | `/etc/nginx/sites-available/default`               |

Secrets: the app reads `/etc/hive/prod.env` (root:drone, 0640). Scripts reach the database
through libpq service `hive` (`~/.pg_service.conf` + `~/.pgpass`). Rotating the database
password means updating both.

## Commands

```bash
scripts/status.sh             # what nginx, systemd and the releases say right now
scripts/preflight.sh          # every prerequisite, PASS/WARN/FAIL; read-only
scripts/smoke.sh              # the live site checked from outside; read-only
scripts/deploy.sh             # deploy HEAD of the checkout's branch
scripts/deploy.sh --build-only  # pull, build + stage the release; touches no running process
scripts/deploy.sh --bootstrap   # once: from the hand-started process (see "First cutover")
scripts/rollback.sh [--force] # go back to the previous successful release
```

## Deploy

1. Takes `flock` on `.deploy.lock`, then refuses unless the state is consistent: nginx
   names a slot, that slot runs and is enabled for boot, the other slot neither runs nor is
   enabled, `bin/<live>` points at `releases/current`, and `releases/active` names it.
2. `git pull --ff-only` (skipped on a detached HEAD).
3. Reads the applied migrations from the database and checks that both the live release and
   the new one can run against them plus the new release's migrations: every migration a
   release does not know must look additive. Otherwise it stops unless
   `ALLOW_DESTRUCTIVE_MIGRATION=1`. This is a grep, not a proof; see the rules below.
4. `pg_dump` into `db-backups/` in the background (newest `BACKUP_KEEP`=14 kept;
   `SKIP_BACKUP=1` skips it).
5. Builds in a separate worktree, `/home/drone/hive-build`, so a build never touches what a
   running process serves. The commit is baked into the binary and returned by `/health`.
   A release that already exists is reused.
6. Waits for the dump, then runs `hive --migrate-only` from the new release with
   `lock_timeout=10s` and `statement_timeout=300s` (`MIGRATION_LOCK_TIMEOUT`,
   `MIGRATION_STATEMENT_TIMEOUT`): a migration stuck on a lock fails instead of stalling the site.
7. Points the idle slot at the release, starts it, checks `/health` (expected commit),
   loopback-only bind, `/health/ready`, `/`.
8. Flips nginx and checks the expected commit through nginx; if that fails, flips back.
9. Enables the new slot for boot, disables the old one, waits 1s, stops the old slot.
10. Writes `releases/active`: only now does the new slot run jobs and accept websockets.
11. Records `releases/current` and `releases/previous`, prunes old releases.
12. Runs `smoke.sh` and ends with one line: `OK: …` or `DEPLOYED, BUT SMOKE FAILED: …`.

On any failure or interrupt (Ctrl-C, dropped SSH), cleanup looks at where nginx routes and
makes everything agree: still the old side, it stops the new slot; the new slot but not yet
verified, it flips back and stops it; the verified new slot, it finishes the handoff (stops
the old side, boot slot, `active`, markers). A second Ctrl-C does not interrupt cleanup.
Run as `drone` only; the scripts refuse other users.

Logs: `journalctl -u hive@blue -u hive@green -f`.

### Release build options

The build needs the `cargo-leptos` version pinned in `.cargo/cargo-leptos-version`, which a host
running an older release cannot preflight yet: install it before the first deploy of this build;
`build_release` and `preflight.sh` refuse any other. Install it with
`cargo install --locked --version "$(cat .cargo/cargo-leptos-version)" cargo-leptos`.

From the checkout root, use the shared release build command to create the server
binary and hashed, precompressed site assets. The default build runs its phases
in sequence so they can share the host's CPU and memory budget.

```bash
bash -c 'source scripts/lib.sh && build_release'
```

On a build host with capacity for two Cargo processes, set
`HIVE_RELEASE_PARALLEL=1` to overlap the native and frontend phases. It needs bash 4.3 or newer and falls back to the sequential build on older shells.
`CARGO_BUILD_JOBS` limits each Cargo process; on a host with about 35 CPUs, 16 jobs per
process worked well.

```bash
HIVE_RELEASE_PARALLEL=1 CARGO_BUILD_JOBS=16 bash -c 'source scripts/lib.sh && build_release'
```

`flake.nix` pins `cargo-leptos` to the same version file, but its two hashes do not follow
it. After changing the version, rebuild the dev shell and copy the hashes Nix reports.

Release builds use Binaryen's `-Oz` by default. Add the following environment
setting to either command for a smaller package with a longer optimization pass.

```bash
export LEPTOS_WASM_OPT_FEATURES=-Oz,--converge,--enable-bulk-memory,--enable-nontrapping-float-to-int
```

## Rollback

Starts `releases/previous` on the idle slot and flips to it, with the same handoff as a
deploy. Refuses (unless `--force`) if any migration applied in the database that the previous
release does not know looks destructive, including migrations applied by a deploy that
failed later. A failed deploy never touches `previous`, so it stays a valid target.
Browser tabs loaded from the newer release send MessagePack to the binary server functions,
which a release from before the MessagePack change cannot decode, and a banner response
without `content_html` that this release's tabs expect; those tabs need a reload after such a rollback. Afterwards `deploy.sh` refuses to ship the rolled-back commit again: push a fix or a revert
first (or set `REDEPLOY_ROLLED_BACK=1`).

## Rules

- **Every migration must keep the previous release working.** Additive changes only; drops,
  renames and new `NOT NULL` columns take two deploys. Migrations run before traffic flips,
  so a deploy that fails after migrating has still changed the schema. Restoring a dump
  loses every write made since it was taken.
- **Browser and server must stay compatible for one release.** Pages and the service worker
  keep old JS/WASM running against the new server. Server-function arguments and WebSocket
  message types change additively, or the change ships in two releases.
- **One active instance at a time.** `releases/active` names the instance that runs
  background jobs and accepts websockets. The scripts move it only after nginx verifiably
  serves the new slot and the old slot has stopped, so the two never run jobs or hold
  players at the same time. As a backstop, `tournament_start`, `game_cleanup`,
  `challenge_cleanup` and `hash_backfill` also take advisory locks and `email_drain` leases its
  batch; the other jobs rely on `active` alone.
- **Players reconnect once at the flip.** Until the handoff, the new slot answers websocket
  upgrades with 503 and clients retry (2s, then 4s). Everyone ends up on the new slot after
  the old one has stopped, so every move made through the old slot is already in the
  database when they load state. Expect a 2–6s "connecting" spinner.
- nginx sends `/pkg/` to the active app for Brotli and gzip negotiation. Its disk fallback
  looks in both slots (gzip only), so a page rendered by the previous release can still fetch
  its modules after the flip. A tab caught mid-load during the initial bootstrap may need a refresh.
  The app, not nginx, now serves these immutable files, so a cold-cache rush right after a
  deploy shares one process with websocket traffic. Add an nginx `proxy_cache` for `/pkg/` if
  that shows up in latency.
- **Install the new nginx site before the first deploy of this build.** Smoke fails unless
  `/pkg/` reaches the app and answers `Content-Encoding: br`; `preflight.sh` fails while the
  site still serves `/pkg/` straight from disk. Copy `scripts/nginx/sites-enabled-default.example`
  to `/etc/nginx/sites-available/default` and `sudo nginx -t && sudo nginx -s reload`, then deploy.
- `hive-hydra` talks to `http://localhost:3999`, which follows the live slot.

## Recovering

`deploy.sh` and `rollback.sh` print the problems and `status.sh` output when they refuse.
Decide which slot should be live (normally the one nginx names and `/health` answers through
`via nginx`), then make the rest agree:

```bash
sudo systemctl stop hive@<other>                    # other slot still running
sudo systemctl enable hive@<live>                   # boot state wrong
sudo systemctl disable hive@<other>
echo <sha of bin/<live>> > /home/drone/hive/releases/current   # marker stale
echo <release live before it> > /home/drone/hive/releases/previous   # rollback target
echo 127.0.0.1:<live port> > /home/drone/hive/releases/active  # only once the other side is stopped
```

If nginx names a slot that is not running, start it (`sudo systemctl start hive@<colour>`)
or point nginx at the running one (`sudo /usr/local/sbin/hive-upstream <colour>`). Re-run `status.sh` until it is consistent.

A reboot in the middle of a deploy can leave the newly enabled slot running but not active
(`status.sh`: it runs, nginx names it, `active` names the other one): websockets get 503 and no
jobs run. If that slot answers `/health` with the release you meant to ship, make it active:
`echo 127.0.0.1:<its port> > /home/drone/hive/releases/active`, then fix the markers as above.

## First cutover (one-time)

Today the app runs by hand in drone's tmux on `0.0.0.0:3000`. The cutover first moves nginx
to the new config while it still routes to that old process, then `deploy.sh --bootstrap`
brings up **green**, flips to it, and stops the old process itself. Steps marked **(leex)**
need full sudo (`leex` or `ion`); everything else runs as **drone** (`sudo su - drone`), which
has no sudo beyond `sudoers/hive-deploy`. Every step ends with a checkpoint: paste the output.

### Before the window

```bash
# (drone) BEFORE pulling the merge: record the commit the running binary was built from.
cd /home/drone/hive
git rev-parse HEAD > ~/old-release.sha
git log -1 --format='%h %ci' ; stat -c '%y' .cargo/target/release/apis   # commit not newer than the binary
# the running process's real LEPTOS_* settings, reused to start it again by hand
chmod 600 .env                                              # prod secrets, until step 6
OLD_PID=$(pgrep -f '\.cargo/target/release/apis$'); echo "$OLD_PID"
(umask 077; cp /proc/$OLD_PID/environ ~/old-process.environ)   # its whole environment
tr '\0' '\n' < ~/old-process.environ | cut -d= -f1 | sort | tr '\n' ' '; echo   # names only
chmod 700 db-backups && chmod 600 db-backups/*.dump
git pull --ff-only

# (drone) database service for pg_dump, migrations and psql; busybee secrets
printf '[hive]\nhost=localhost\ndbname=hive-local\nuser=hive-dev\n' > ~/.pg_service.conf
echo 'localhost:5432:hive-local:hive-dev:<PASSWORD>' > ~/.pgpass && chmod 600 ~/.pgpass
mkdir -p ~/.config/busybee && chmod 700 ~/.config/busybee   # then the DISCORD_*/BUSYBEE_* lines, 0600

# (leex)
sudo usermod -aG systemd-journal drone

# (drone) warm the build (separate worktree; the running process is untouched), then check
scripts/deploy.sh --build-only
scripts/preflight.sh
```

**Checkpoint A.** PASS for tools, database access, the recorded old commit, nginx
mime/gzip_static, www-data access, disk, `release built`, pending migrations listed, schema
fit. FAIL only for `/etc/hive/*`, `common.env`, `systemd knows hive@.service`, the helper,
sudo and `nginx -t` (steps 2–3). WARN for the nginx site (step 3), hydra base URL (step 4),
systemd-journal (until the reboot), `tracked changes: .env`, `:3000` and `:8080 listens publicly`. Read the pending migrations'
SQL together.

### In the window

**1. Rotate the database password, then reboot.** (leex) Check open realtime games and
tournament starts, pause UptimeRobot, stop hydra and busybee. Then (drone), immediately before
the reboot (the running app keeps its open connections, but new ones need the new password):

```bash
cd /home/drone/hive
bash <<'ROTATE'
set -euo pipefail
URL=$(sed -nE 's/^DATABASE_URL="?([^"]*)"?$/\1/p' .env | head -1)
[[ $URL =~ ^postgres(ql)?://([^:@/]+):([^@]*)@([^:/]*)(:([0-9]*))?/(.+)$ ]] || { echo "DATABASE_URL did not parse"; exit 1; }
U=${BASH_REMATCH[2]} H=${BASH_REMATCH[4]} PORT=${BASH_REMATCH[6]:-5432} DB=${BASH_REMATCH[7]}
grep -q "^$H:$PORT:$DB:$U:" ~/.pgpass || { echo "no .pgpass line for $H:$PORT:$DB:$U"; exit 1; }
NEW=$(od -An -N24 -tx1 /dev/urandom | tr -d ' \n')
umask 077
echo "$NEW" > ~/.db-password.new                        # kept until step 6, in case a step below fails
cp .env ~/.env.before-rotation; cp ~/.pgpass ~/.pgpass.before-rotation
sed -E "s#^DATABASE_URL=.*#DATABASE_URL=\"postgres://$U:$NEW@$H:$PORT/$DB\"#" .env > .env.rotating
sed -E "s#^($H:$PORT:$DB:$U):.*#\1:$NEW#" ~/.pgpass > ~/.pgpass.rotating
printf "ALTER ROLE CURRENT_USER PASSWORD '%s';\n" "$NEW" | psql service=hive -X -q -v ON_ERROR_STOP=1
mv .env.rotating .env; mv ~/.pgpass.rotating ~/.pgpass
echo "new password works: $(psql service=hive -XAtc 'select current_user')"
ROTATE
ls -l .env ~/.pgpass
```

Expect `new password works: hive-dev` and both files `-rw-------`. If it stops before or at
`ALTER ROLE`, nothing changed for Postgres: delete the `*.rotating` files and re-run. If it
stops after `ALTER ROLE`, Postgres already has the new password, which is in
`~/.db-password.new`: run the two `mv` commands (or, if the `*.rotating` files are missing, put
that password into `.env` and the `.pgpass` line by hand). Never restore the `*.before-rotation`
files then; they hold the old password. Then (leex) `sudo reboot`, and check `uname -r` = `6.12.111+deb13-amd64`. (drone)
`scripts/tmux-session.sh`; in its `shell` window start the old binary (no rebuild, old code):

```bash
bash -c 'while IFS= read -r -d "" kv; do [[ $kv == DATABASE_URL=* ]] || export "$kv"; done < ~/old-process.environ; exec .cargo/target/release/apis'   # bash (drone's shell is zsh); DATABASE_URL comes from .env
```

**Checkpoint 1.** The site loads, the hydra/busybee/psql windows run without errors.

**2. System files.** (leex), from `/home/drone/hive`:

```bash
sudo install -d -m 755 /etc/hive
sudo install -m 640 -o root -g drone .env /etc/hive/prod.env
sudo install -m 644 scripts/systemd/hive@.service /etc/systemd/system/
sudo install -m 644 scripts/systemd/common.env scripts/systemd/blue.env scripts/systemd/green.env /etc/hive/
sudo install -m 755 -o root -g root scripts/sbin/hive-upstream /usr/local/sbin/hive-upstream
sudo systemctl daemon-reload
sudo visudo -cf scripts/sudoers/hive-deploy && \
  sudo install -m 440 scripts/sudoers/hive-deploy /etc/sudoers.d/hive-deploy
```

**Checkpoint 2.** (drone) `scripts/preflight.sh`: no FAIL. WARN only for the nginx site, the
hydra base URL, `tracked changes: .env` and `:3000`.

**3. nginx, still pointing at the old process.** (leex)

```bash
sudo cp /etc/nginx/sites-available/default /etc/nginx/default.bak
sudo install -m 644 scripts/nginx/sites-enabled-default.example /etc/nginx/sites-available/default   # diff reviewed 2026-10-06
echo "server 127.0.0.1:3000;" | sudo tee /etc/nginx/hive-upstream.conf
sudo nginx -t && sudo nginx -s reload
diff /etc/nginx/default.bak /etc/nginx/sites-available/default
```

**Checkpoint 3.** `nginx -t` OK; the diff shows only the blue-green changes; the site still
loads (bundles come from the old process through the `@app` fallback);
`curl -s -o /dev/null -w '%{http_code}\n' http://127.0.0.1:3999/` prints `200`.
Undo: `sudo cp /etc/nginx/default.bak /etc/nginx/sites-available/default && sudo rm
/etc/nginx/hive-upstream.conf && sudo nginx -t && sudo nginx -s reload`.

**4. hydra onto 3999.** (drone) Add `HIVE_HYDRA_BASE_URL=http://localhost:3999` to
`~/.config/hive-hydra/env`, Ctrl-C the hydra window, `scripts/run-hydra.sh`.

**Checkpoint 4.** Bots still play (3999 still routes to the old process).

**5. Bootstrap.** (drone)

```bash
LIVE_SHA=$(cat ~/old-release.sha) scripts/deploy.sh --bootstrap
```

It does not pull: it deploys the commit checkpoint A checked. It checks the schema against
both commits, backs up, migrates, starts green, flips nginx, verifies it through nginx
(flips back to the old process if not), stops the old process (SIGKILL after 3s), hands jobs
and websockets to green, and runs the smoke checks. Players reconnect within ~5–15s.

**Checkpoint 5.** The log (`deploy-logs/*-bootstrap.log`) ends with
`OK: green is live with release … smoke passed`.

**6. Retire the old setup.** (drone)

```bash
git checkout .env
rm deploy.sh psql.sh ~/.env.before-rotation ~/.pgpass.before-rotation ~/.db-password.new   # psql.sh: old, leaked password
(crontab -l 2>/dev/null; echo '@reboot /home/drone/hive/scripts/tmux-session.sh') | crontab -   # hydra + busybee after reboots
scripts/preflight.sh
```

**Checkpoint 6.** No FAIL. Then resume UptimeRobot with the `/health` monitor, and check by
hand: a password-reset mail arrives, a push notification arrives, Discord linking works, a
bot accepts a challenge.

### Backing out

Until step 6 the old setup is intact: the separate build never touched `.cargo/target` or
`target/site` in the checkout, and the tracked `.env` still holds the prod values. Do not run
`cargo leptos` in the checkout during the window. Before step 5: put hydra back (remove
`HIVE_HYDRA_BASE_URL` from its env, restart `scripts/run-hydra.sh`), then undo step 3 (above).
After step 5, as drone (after step 6, first `cp /etc/hive/prod.env .env && chmod 600 .env`):

```bash
rm -f releases/active releases/current releases/previous   # green stops jobs and new websockets
sudo systemctl stop hive@green && sudo systemctl disable hive@green   # returns once green has exited
# only now, in the tmux shell window: the step 1 command (the old process), then:
sudo /usr/local/sbin/hive-upstream blue                    # :3000 = the old process
```

The site answers 502 for the few seconds between stopping green and the flip. That is on
purpose: the old process is always active, so it must never run next to green.

Run the whole window inside tmux: a dropped SSH session kills a foreground `deploy.sh`.

## tmux

`scripts/tmux-session.sh` creates (or attaches to) session `hive`: `hive` (slot logs),
`hydra`, `busybee`, `psql`, `puzzle-bot`, `shell`. Commands run in the account's interactive
login shell so cron startup loads the usual PATH. A crashed window drops to a login shell
showing the error. The `psql` window waits up to 60 seconds for PostgreSQL before connecting.
Needs `~/.config/hive-hydra/env` and `~/.config/busybee/env` (both 0600; DISCORD_*, BUSYBEE_*),
`busybee/venv`, `~/puzzle-bot` with its configured environment and `uv` on PATH, the `hive`
libpq service, and `drone` in group `systemd-journal`.
For a session after every reboot: `@reboot /home/drone/hive/scripts/tmux-session.sh` in
drone's crontab.

## Checking a deploy

After every deploy or rollback, `scripts/smoke.sh` should end with `smoke: 0 failed`. To watch
a flip as it happens, run these in a second terminal during the deploy:

```bash
while true; do curl -s -m 2 https://hivegame.com/health; echo; sleep 0.2; done
```

The commit should change once, with no errors. To check old bundles survive the flip, grab
one before deploying and poll it until after:

```bash
B=$(curl -s https://hivegame.com/ | grep -oE '/pkg/HiveGame[^"]+\.wasm' | head -1)
while true; do curl -sf -o /dev/null -w "%{http_code} $B\n" "https://hivegame.com$B"; sleep 0.5; done
```
