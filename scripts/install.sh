#!/usr/bin/env bash
# Install the bento kit into a Laravel for Rust project.
#
# Usage: scripts/install.sh [PROJECT_DIR]   (default: the current directory)
#
# - skills/laravel-rust-traps      -> PROJECT/.claude/skills/laravel-rust-traps (replaced on each run)
# - rules/AGENTS.md, rules/CLAUDE.md -> PROJECT/ (written only when absent or written by bento before;
#                                      a file of yours is left alone and reported)
# - rules/cursor/laravel-rust.mdc  -> PROJECT/.cursor/rules/laravel-rust.mdc
# Then prints the MCP setup command. Idempotent, no sudo, writes nothing outside PROJECT.
set -euo pipefail

KIT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
MARKER="Generated from skills/laravel-rust-traps by scripts/gen_rules.py"

case "${1:-}" in
  -h|--help) sed -n '2,10p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'; exit 0 ;;
esac
[ $# -le 1 ] || { echo "usage: $0 [PROJECT_DIR]" >&2; exit 2; }

PROJECT="$(cd "${1:-.}" && pwd)"
KIT_VERSION="$(grep -o '\*\*[0-9][^*]*\*\*' "$KIT/KIT_VERSION.md" | head -n 1 | tr -d '*')"

if [ ! -f "$PROJECT/Cargo.toml" ]; then
  echo "error: $PROJECT has no Cargo.toml" >&2
  exit 1
fi
if ! grep -q 'laravel-rust' "$PROJECT/Cargo.toml"; then
  echo "warning: $PROJECT/Cargo.toml does not depend on laravel-rust" >&2
fi
if [ -f "$PROJECT/Cargo.lock" ]; then
  locked="$(grep -A1 '^name = "laravel-rust"$' "$PROJECT/Cargo.lock" | sed -n 's/^version = "\(.*\)"/\1/p' | head -n 1)"
  if [ -n "$locked" ] && [ "$locked" != "$KIT_VERSION" ]; then
    echo "warning: project locks laravel-rust $locked, the kit is checked against $KIT_VERSION" >&2
  fi
fi

# Skill: a directory the kit owns, so it is replaced as a whole (a removed file does not linger).
mkdir -p "$PROJECT/.claude/skills"
rm -rf "$PROJECT/.claude/skills/laravel-rust-traps"
cp -R "$KIT/skills/laravel-rust-traps" "$PROJECT/.claude/skills/"
echo "skill    .claude/skills/laravel-rust-traps"

# Root rules: never overwrite a file the kit did not write.
for name in AGENTS.md CLAUDE.md; do
  dest="$PROJECT/$name"
  if [ ! -e "$dest" ] || grep -qF "$MARKER" "$dest"; then
    cp "$KIT/rules/$name" "$dest"
    echo "rules    $name"
  else
    echo "skipped  $name: exists and was not written by bento; merge $KIT/rules/$name by hand if you want it"
  fi
done

mkdir -p "$PROJECT/.cursor/rules"
cp "$KIT/rules/cursor/laravel-rust.mdc" "$PROJECT/.cursor/rules/laravel-rust.mdc"
echo "rules    .cursor/rules/laravel-rust.mdc"

if [ -d "$PROJECT/.agents/skills" ]; then
  echo
  echo "note: the official skills are in .agents/skills; Claude Code reads .claude/skills. To use them there too:"
  echo "  cp -R \"$PROJECT\"/.agents/skills/* \"$PROJECT/.claude/skills/\""
fi

BIN="$KIT/mcp/target/release/bento-mcp"
echo
echo "MCP server (optional):"
if [ ! -x "$BIN" ]; then
  echo "  cargo build --release --manifest-path \"$KIT/mcp/Cargo.toml\""
fi
echo "  (cd \"$PROJECT\" && cargo fetch && claude mcp add bento -- \"$BIN\")"
echo "  Cursor: see the MCP section of $KIT/README.md"
