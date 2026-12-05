#!/bin/sh
# Read guard for Claude Code and GitHub Copilot (PreToolUse / preToolUse).
#
# Denies a full read of a large Markdown file and points the agent at
# `mdnav toc -f agent` instead. It fails open: any problem (bad stdin, missing
# jq or mdnav, jq error, unreadable or non-regular file, `mdnav toc` failing)
# allows the read. It always exits 0, never prints an allow decision and
# never exits 2. Stdout is empty or one compact JSON object.
#
# Payload shapes (the first two are snake_case, the last is camelCase):
#   Claude Code:                tool_name "Read", tool_input.file_path, offset, limit
#   Copilot, Claude-style hook: tool_name "Read", tool_input.path, view_range
#   Copilot, native hook:       toolName "view", toolArgs.path (object or JSON string), view_range
#
# Requires jq and mdnav on PATH. Uses only jq, mdnav, wc and tail.
#
# Known fail-open: a path containing a backslash, tab, newline or CR is escaped by jq
# (@tsv) and never matches a file, so such a read is allowed.

MAX_LINES=50
MAX_BYTES=3000

command -v jq >/dev/null 2>&1 || exit 0
command -v mdnav >/dev/null 2>&1 || exit 0

fields=$(jq -r '
  if type!="object" then empty
  elif has("toolName") then (.toolArgs|if type=="string" then fromjson else . end) as $a
    | ["camel", .toolName, ($a.path//""), ((($a.view_range//[])|length)>0)]
  else (.tool_input//{}) as $i
    | ["snake", (.tool_name//""), ($i.file_path//$i.path//""),
       ($i.offset!=null or $i.limit!=null or ((($i.view_range//[])|length)>0))]
  end | @tsv' 2>/dev/null) || exit 0
[ -n "$fields" ] || exit 0

# A tab is IFS whitespace, so an empty field shifts the others left. The
# checks below turn every such shift into an allow.
tab=$(printf '\t')
IFS=$tab read -r style tool path ranged <<EOF
$fields
EOF

case "$style:$tool" in
  snake:Read | camel:view) ;;
  *) exit 0 ;;
esac
[ "$ranged" = false ] || exit 0
case "$path" in
  *.[mM][dD]) ;;
  *) exit 0 ;;
esac
[ -f "$path" ] && [ -r "$path" ] || exit 0

bytes=$(wc -c 2>/dev/null < "$path") || exit 0
lines=$(wc -l 2>/dev/null < "$path") || exit 0
bytes=${bytes##* }
lines=${lines##* }
case "$bytes$lines" in
  '' | *[!0-9]*) exit 0 ;;
esac
# wc -l counts newlines; a last line without one still counts as a line.
if [ "$bytes" -gt 0 ]; then
  last=$(tail -c 1 2>/dev/null < "$path")
  [ -n "$last" ] && lines=$((lines + 1))
fi

if [ "$lines" -le "$MAX_LINES" ] && [ "$bytes" -le "$MAX_BYTES" ]; then
  exit 0
fi

mdnav toc -- "$path" </dev/null >/dev/null 2>&1 || exit 0

# The reason shows a command the agent will run: single-quote the path for sh,
# writing each ' as '\'' so no file name can inject shell syntax.
sq="'"
bs=$(printf '\134')
rest=$path
quoted=
while :; do
  case $rest in
    *"$sq"*)
      quoted=$quoted${rest%%"$sq"*}$sq$bs$sq$sq
      rest=${rest#*"$sq"}
      ;;
    *)
      quoted=$quoted$rest
      break
      ;;
  esac
done
quoted=$sq$quoted$sq

if [ "$style" = snake ]; then
  reason="Large Markdown file ($lines lines, $bytes bytes): do not read it whole. First run this command:
mdnav toc -f agent -- $quoted
Then use mdnav sec, or a ranged read with the printed offset and limit (offset and limit, or view_range [offset, offset+limit-1], whichever the read tool takes). For a deliberate full read (for example before an edit), call Read again with offset: 1, limit: $lines (or view_range [1, -1])."
  json=$(jq -nc --arg r "$reason" '{hookSpecificOutput:{hookEventName:"PreToolUse",permissionDecision:"deny",permissionDecisionReason:$r}}' 2>/dev/null) || exit 0
else
  reason="Large Markdown file ($lines lines, $bytes bytes): do not read it whole. First run this command:
mdnav toc -f agent -- $quoted
Then use mdnav sec, or a ranged read with the printed offset/limit as view_range [offset, offset+limit-1]. For a deliberate full read (for example before an edit), call view again with view_range [1, -1]."
  json=$(jq -nc --arg r "$reason" '{permissionDecision:"deny",permissionDecisionReason:$r}' 2>/dev/null) || exit 0
fi
[ -n "$json" ] || exit 0
printf '%s\n' "$json"
exit 0
