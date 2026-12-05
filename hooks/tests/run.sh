#!/bin/sh
# Tests for hooks/mdnav-read-guard.sh.
# Usage: GUARD_SHELL=<dash|sh> sh hooks/tests/run.sh   (mdnav and jq must be on PATH)
# Prints "ok <id>" or "not ok <id> - <why>" per case, then "# passed X/Y". Exit 1 on any failure.

ROOT=$(cd "$(dirname "$0")/../.." && pwd) || exit 1
GUARD=$ROOT/hooks/mdnav-read-guard.sh
PAYLOADS=$ROOT/hooks/tests/payloads
SNIPPET=$ROOT/hooks/claude/settings.snippet.json
COPILOT=$ROOT/hooks/copilot/mdnav-read-guard.json

GUARD_SHELL=${GUARD_SHELL:-sh}
SHELL_BIN=$(command -v "$GUARD_SHELL") || { echo "GUARD_SHELL $GUARD_SHELL not found" >&2; exit 1; }
for tool in jq mdnav wc tail git; do
  command -v "$tool" >/dev/null 2>&1 || { echo "missing tool: $tool" >&2; exit 1; }
done

DIR=$(mktemp -d) || exit 1
trap 'chmod 644 "$DIR/locked.md" 2>/dev/null; rm -rf "$DIR"' EXIT
trap 'exit 1' INT TERM HUP

TOTAL=0
PASSED=0
LIMIT=

pass() {
  TOTAL=$((TOTAL + 1))
  PASSED=$((PASSED + 1))
  echo "ok $1"
}

fail() {
  TOTAL=$((TOTAL + 1))
  echo "not ok $1 - $2"
}

# --- fixtures -------------------------------------------------------------

# mkfile <name> <lines> <bytes>: heading on line 1, then padded "## " headings, exact size.
mkfile() {
  awk -v n="$2" -v b="$3" 'BEGIN {
    printf "# T\n"
    r = b - 4; m = n - 1; base = int(r / m); extra = r % m
    for (i = 1; i <= m; i++) {
      len = base + (i <= extra ? 1 : 0)
      printf "## "
      for (j = 4; j < len; j++) printf "x"
      printf "\n"
    }
  }' > "$DIR/$1"
}

# expect_size <name> <lines> <bytes>: abort when a fixture is not what the cases assume.
expect_size() {
  l=$(wc -l < "$DIR/$1")
  b=$(wc -c < "$DIR/$1")
  l=${l##* }
  b=${b##* }
  if [ "$l" -ne "$2" ] || [ "$b" -ne "$3" ]; then
    echo "fixture $1: expected $2 lines, $3 bytes; got $l, $b" >&2
    exit 1
  fi
}

awk 'BEGIN {
  print "# Big"
  for (i = 1; i <= 11; i++) {
    print "## Section " i
    print ""
    if (i == 9) print "The code word is ZETA-7731."; else print "Body text of section " i "."
    print "More text."
    print "Last."
  }
  for (i = 1; i <= 4; i++) print "Tail line " i
}' > "$DIR/big.md"
awk 'BEGIN { print "# Small"; for (i = 2; i <= 10; i++) print "line " i }' > "$DIR/small.md"
mkfile wide.md 10 3500
mkfile b3000.md 10 3000
mkfile b3001.md 10 3001
awk 'BEGIN { print "# Edge"; for (i = 2; i <= 50; i++) print "line " i }' > "$DIR/edge50.md"
awk 'BEGIN { print "# Edge"; for (i = 2; i <= 51; i++) printf "line %d%s", i, (i < 51 ? "\n" : "") }' > "$DIR/edge51-nonl.md"
awk 'BEGIN { ORS = "\r\n"; print "# Edge"; for (i = 2; i <= 51; i++) print "line " i }' > "$DIR/edge51-crlf.md"
awk 'BEGIN { for (i = 1; i <= 60; i++) print "plain line " i }' > "$DIR/nohead.md"
awk 'BEGIN { print "# Huge"; for (i = 2; i <= 16000; i++) { if (i % 100 == 0) print "## Part " i; else print "line " i } }' > "$DIR/huge.md"
# On a case-insensitive filesystem BIG.MD is big.md itself.
[ -e "$DIR/BIG.MD" ] || cp "$DIR/big.md" "$DIR/BIG.MD"
cp "$DIR/big.md" "$DIR/big.txt"
cp "$DIR/big.md" "$DIR/sp ace's ü.md"
cp "$DIR/big.md" "$DIR/locked.md"
chmod 000 "$DIR/locked.md"
ln -s big.md "$DIR/link.md"
mkdir "$DIR/dir.md"
expect_size big.md 60 "$(wc -c < "$DIR/big.md" | tr -d ' ')"
expect_size small.md 10 "$(wc -c < "$DIR/small.md" | tr -d ' ')"
expect_size wide.md 10 3500
expect_size b3000.md 10 3000
expect_size b3001.md 10 3001
expect_size edge50.md 50 "$(wc -c < "$DIR/edge50.md" | tr -d ' ')"
expect_size nohead.md 60 "$(wc -c < "$DIR/nohead.md" | tr -d ' ')"
expect_size huge.md 16000 "$(wc -c < "$DIR/huge.md" | tr -d ' ')"
[ "$(wc -c < "$DIR/edge50.md")" -le 3000 ] || { echo "edge50.md over 3000 bytes" >&2; exit 1; }
[ "$(wc -l < "$DIR/edge51-nonl.md")" -eq 50 ] || { echo "edge51-nonl.md must end without a newline" >&2; exit 1; }

# PATH variants: real tools only, so a missing tool is really missing.
JQ=$(command -v jq)
MDNAV=$(command -v mdnav)
WC=$(command -v wc)
TAIL=$(command -v tail)
mkdir "$DIR/bin-nojq" "$DIR/bin-nomdnav" "$DIR/bin-mdnav2"
ln -s "$MDNAV" "$DIR/bin-nojq/mdnav"
ln -s "$WC" "$DIR/bin-nojq/wc"
ln -s "$TAIL" "$DIR/bin-nojq/tail"
ln -s "$JQ" "$DIR/bin-nomdnav/jq"
ln -s "$WC" "$DIR/bin-nomdnav/wc"
ln -s "$TAIL" "$DIR/bin-nomdnav/tail"
printf '#!/bin/sh\nexit 2\n' > "$DIR/bin-mdnav2/mdnav"
chmod 755 "$DIR/bin-mdnav2/mdnav"
ln -s "$JQ" "$DIR/bin-mdnav2/jq"
ln -s "$WC" "$DIR/bin-mdnav2/wc"
ln -s "$TAIL" "$DIR/bin-mdnav2/tail"

mkdir "$DIR/rendered"

# render <payload-id> -> prints the rendered payload path
render() {
  if [ -f "$PAYLOADS/$1.raw" ]; then
    cp "$PAYLOADS/$1.raw" "$DIR/rendered/$1"
  else
    jq -c --arg d "$DIR" 'walk(if type=="string" then gsub("@DIR@";$d) else . end)' "$PAYLOADS/$1.json" > "$DIR/rendered/$1" || return 1
  fi
  echo "$DIR/rendered/$1"
}

# --- assertions -------------------------------------------------------------

# sq_escape <text>: the text with each single quote written as '\'' (for a single-quoted shell word)
sq_escape() {
  printf '%s' "$1" | sed "s/'/'\\\\''/g"
}

# reason_missing <reason> <needle...>: prints the first needle the reason lacks
reason_missing() {
  rm_reason=$1
  shift
  for rm_needle in "$@"; do
    case "$rm_reason" in
      *"$rm_needle"*) ;;
      *) printf '%s' "$rm_needle"; return 0 ;;
    esac
  done
  return 0
}

# check_output <id> <expect> <fixture-name> <stdout>
check_output() {
  co_id=$1
  co_expect=$2
  co_name=$3
  co_out=$4
  case "$co_out" in
    *'"allow"'*) fail "$co_id" 'stdout contains "allow"'; return ;;
  esac
  case "$co_expect" in
    allow)
      [ -z "$co_out" ] || { fail "$co_id" "expected empty stdout, got: $co_out"; return; }
      ;;
    deny-snake)
      [ "$(printf '%s\n' "$co_out" | jq -s length 2>/dev/null)" = 1 ] || { fail "$co_id" "stdout is not exactly one JSON object: $co_out"; return; }
      printf '%s' "$co_out" | jq -e '(keys==["hookSpecificOutput"]) and .hookSpecificOutput.hookEventName=="PreToolUse" and .hookSpecificOutput.permissionDecision=="deny"' >/dev/null 2>&1 || { fail "$co_id" "bad deny shape: $co_out"; return; }
      co_reason=$(printf '%s' "$co_out" | jq -r '.hookSpecificOutput.permissionDecisionReason')
      co_miss=$(reason_missing "$co_reason" 'mdnav toc -f agent' "$(sq_escape "$DIR/$co_name")" offset limit view_range)
      [ -z "$co_miss" ] || { fail "$co_id" "reason lacks '$co_miss': $co_reason"; return; }
      ;;
    deny-camel)
      [ "$(printf '%s\n' "$co_out" | jq -s length 2>/dev/null)" = 1 ] || { fail "$co_id" "stdout is not exactly one JSON object: $co_out"; return; }
      printf '%s' "$co_out" | jq -e '.permissionDecision=="deny" and (has("hookSpecificOutput")|not)' >/dev/null 2>&1 || { fail "$co_id" "bad deny shape: $co_out"; return; }
      co_reason=$(printf '%s' "$co_out" | jq -r '.permissionDecisionReason')
      co_miss=$(reason_missing "$co_reason" 'mdnav toc -f agent' "$(sq_escape "$DIR/$co_name")" view_range)
      [ -z "$co_miss" ] || { fail "$co_id" "reason lacks '$co_miss': $co_reason"; return; }
      ;;
  esac
  pass "$co_id"
}

# run_case <id> <expect> <fixture-name> [payload-id] [PATH override]
run_case() {
  rc_id=$1
  rc_payload=${4:-$1}
  rc_file=$(render "$rc_payload") || { fail "$rc_id" "cannot render payload $rc_payload"; return; }
  rc_t0=$(date +%s)
  if [ -n "${5:-}" ]; then
    rc_out=$(env PATH="$5" "$SHELL_BIN" "$GUARD" < "$rc_file" 2>/dev/null)
  else
    rc_out=$("$SHELL_BIN" "$GUARD" < "$rc_file" 2>/dev/null)
  fi
  rc_rc=$?
  rc_t1=$(date +%s)
  [ "$rc_rc" -eq 0 ] || { fail "$rc_id" "exit status $rc_rc"; return; }
  if [ -n "$LIMIT" ] && [ $((rc_t1 - rc_t0)) -ge "$LIMIT" ]; then
    fail "$rc_id" "took $((rc_t1 - rc_t0)) s, limit $LIMIT s"
    return
  fi
  check_output "$rc_id" "$2" "$3" "$rc_out"
}

# reason_command_case <id> <payload-id> <cwd> [exact-command]: the command line in the deny reason
# must be `mdnav toc -f agent -- '<path>'` (nothing after the closing quote), and running it with
# sh -c in <cwd> must exit 0, print the TOC and run nothing from the file name.
reason_command_case() {
  rcc_file=$(render "$2") || { fail "$1" "cannot render payload $2"; return; }
  rcc_out=$(cd "$3" && "$SHELL_BIN" "$GUARD" < "$rcc_file" 2>/dev/null)
  rcc_reason=$(printf '%s' "$rcc_out" | jq -r '.permissionDecisionReason // .hookSpecificOutput.permissionDecisionReason // empty')
  rcc_cmd=$(printf '%s\n' "$rcc_reason" | grep '^mdnav toc -f agent ')
  [ -n "$rcc_cmd" ] || { fail "$1" "no command line in the reason; stdout: $rcc_out"; return; }
  case "$rcc_cmd" in
    "mdnav toc -f agent -- '"*"'") ;;
    *) fail "$1" "command is not mdnav toc -f agent -- '<path>': $rcc_cmd"; return ;;
  esac
  if [ -n "${4:-}" ] && [ "$rcc_cmd" != "$4" ]; then
    fail "$1" "command is '$rcc_cmd', want '$4'"
    return
  fi
  rm -f "$DIR/PWNED"
  (cd "$3" && sh -c "$rcc_cmd") > "$DIR/rcc.out" 2>&1 || { fail "$1" "reason command exits non-zero: $(cat "$DIR/rcc.out")"; return; }
  grep -q 'Section 9' "$DIR/rcc.out" || { fail "$1" "reason command did not print the TOC"; return; }
  [ ! -e "$DIR/PWNED" ] || { fail "$1" "reason command ran code from the file name"; return; }
  pass "$1"
}

# --- Claude Code payloads -------------------------------------------------------

run_case c01 deny-snake big.md
run_case c02 allow big.md
run_case c03 allow big.md
run_case c04 allow big.md
run_case c05 deny-snake big.md
run_case c06 allow small.md
run_case c07 deny-snake wide.md
run_case c08 allow edge50.md
run_case c09 deny-snake edge51-nonl.md
run_case c09b deny-snake edge51-crlf.md
run_case c10 allow b3000.md
run_case c11 deny-snake b3001.md
run_case c12 allow nohead.md
run_case c13 deny-snake BIG.MD
run_case c14 allow big.txt
run_case c15 allow dir.md
run_case c16 allow missing.md
if [ "$(id -u)" = 0 ]; then
  echo "# skip c17 (running as root, mode 000 does not block root)"
else
  run_case c17 allow locked.md
fi
run_case c18 deny-snake link.md
run_case c19 deny-snake "sp ace's ü.md"
run_case c20 allow big.md
LIMIT=3
run_case c21 deny-snake huge.md
LIMIT=

# --- Copilot running Claude-style hooks ---------------------------------------------

run_case p01 deny-snake big.md
run_case p02 allow big.md
run_case p03 deny-snake big.md
run_case p04 allow small.md

# --- Copilot native hooks --------------------------------------------------------------

run_case n01 deny-camel big.md
run_case n02 allow big.md
run_case n03 allow big.md
run_case n04 deny-camel big.md
run_case n05 allow big.md
run_case n06 allow big.md
run_case n07 allow small.md
run_case n08 deny-camel big.md

# --- deny reason and option-injection hardening ----------------------------

reason_command_case r01 c01 "$DIR" "mdnav toc -f agent -- '$DIR/big.md'"
reason_command_case r02 n01 "$DIR" "mdnav toc -f agent -- '$DIR/big.md'"

# Hostile file names: denied, and the suggested command is safe to run.
cp "$DIR/big.md" "$DIR/\$(touch PWNED).md"
cp "$DIR/big.md" "$DIR/\`touch PWNED\`.md"
cp "$DIR/big.md" "$DIR/a\"b.md"
cp "$DIR/big.md" "$DIR/it's.md"
cp "$DIR/big.md" "$DIR/-x.md"
# shellcheck disable=SC2016 # the file names contain literal $( and backticks
run_case s01 deny-snake '$(touch PWNED).md'
# shellcheck disable=SC2016
run_case s02 deny-snake '`touch PWNED`.md'
run_case s03 deny-snake 'a"b.md'
run_case s04 deny-snake "it's.md"
reason_command_case s01c s01 "$DIR"
reason_command_case s02c s02 "$DIR"
reason_command_case s03c s03 "$DIR"
reason_command_case s04c s04 "$DIR"
reason_command_case s05 s05 "$DIR"

# A relative path that looks like an option must reach mdnav after "--".
cp "$DIR/big.md" "$DIR/-f.md"
d01_file=$(render c01) && jq -c '.tool_input.file_path="-f.md"' "$d01_file" > "$DIR/rendered/d01"
d01_out=$(cd "$DIR" && "$SHELL_BIN" "$GUARD" < "$DIR/rendered/d01" 2>/dev/null)
case "$d01_out" in
  *'"permissionDecision":"deny"'*) pass d01 ;;
  *) fail d01 "leading-dash path was not denied: $d01_out" ;;
esac

# --- fail-open ----------------------------------------------------------------------------

run_case f01 allow big.md
run_case f02 allow big.md
run_case f03 allow big.md
run_case f04 allow big.md
run_case f05 allow big.md c01 "$DIR/bin-nojq"
run_case f06 allow big.md c01 "$DIR/bin-nomdnav"
run_case f07 allow big.md c01 "$DIR/bin-mdnav2"
run_case f08 allow big.md

# --- wiring -------------------------------------------------------------------------------

if jq -e '.hooks.PreToolUse[0].matcher=="Read" and (.hooks.PreToolUse[0].hooks[0].command|endswith("|| true")) and .hooks.PreToolUse[0].hooks[0].timeout==5' "$SNIPPET" >/dev/null 2>&1; then
  pass w01
else
  fail w01 "Claude snippet shape"
fi

if jq -e '.version==1 and .hooks.preToolUse[0].matcher=="view" and .hooks.preToolUse[0].timeoutSec==5 and (.hooks.preToolUse[0]|has("powershell")|not)' "$COPILOT" >/dev/null 2>&1; then
  pass w02
else
  fail w02 "Copilot config shape"
fi

COPILOT_CMD=$(jq -r '.hooks.preToolUse[0].bash' "$COPILOT" 2>/dev/null)
CLAUDE_CMD=$(jq -r '.hooks.PreToolUse[0].hooks[0].command' "$SNIPPET" 2>/dev/null)
N01=$(render n01)

# git_case <id> <expect> <script-mode: copy|none|crlf|outside>
git_case() {
  gc_id=$1
  gc_repo=$DIR/wire-$gc_id
  mkdir -p "$gc_repo"
  if [ "$3" != outside ]; then
    git -C "$gc_repo" init -q 2>/dev/null || { fail "$gc_id" "git init failed"; return; }
  fi
  case "$3" in
    copy)
      mkdir -p "$gc_repo/.github/hooks"
      cp "$GUARD" "$gc_repo/.github/hooks/mdnav-read-guard.sh"
      ;;
    crlf)
      mkdir -p "$gc_repo/.github/hooks"
      awk '{ printf "%s\r\n", $0 }' "$GUARD" > "$gc_repo/.github/hooks/mdnav-read-guard.sh"
      ;;
  esac
  gc_out=$(cd "$gc_repo" && bash -c "$COPILOT_CMD" < "$N01" 2>/dev/null)
  gc_rc=$?
  [ "$gc_rc" -eq 0 ] || { fail "$gc_id" "exit status $gc_rc"; return; }
  if [ "$2" = any ]; then
    pass "$gc_id"
  else
    check_output "$gc_id" "$2" big.md "$gc_out"
  fi
}

git_case w03 deny-camel copy
git_case w04 allow none
git_case w05 allow outside
git_case w06 any crlf

# claude_wire_case <id> <script content or empty for a missing script>
claude_wire_case() {
  cw_home=$DIR/home-$1
  mkdir -p "$cw_home/path/to/mdnav/hooks"
  if [ -n "$2" ]; then
    printf '%s\n' "$2" > "$cw_home/path/to/mdnav/hooks/mdnav-read-guard.sh"
  fi
  cw_out=$(HOME=$cw_home sh -c "$CLAUDE_CMD" < "$DIR/rendered/c01" 2>/dev/null)
  cw_rc=$?
  [ "$cw_rc" -eq 0 ] || { fail "$1" "exit status $cw_rc"; return; }
  [ -z "$cw_out" ] || { fail "$1" "expected empty stdout, got: $cw_out"; return; }
  pass "$1"
}

claude_wire_case w07 ''
claude_wire_case w08 'if then fi ('

echo "# passed $PASSED/$TOTAL"
[ "$PASSED" -eq "$TOTAL" ] || exit 1
exit 0
