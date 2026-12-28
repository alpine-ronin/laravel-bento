#!/bin/sh
# Append the ids of the given posts to posts.txt, one per line, in $EXPORT_DIR (default: storage/app).
# Exits with a non-zero status when the file cannot be written.
set -eu
file="${EXPORT_DIR:-storage/app}/posts.txt"
printf '%s\n' "$@" >>"$file"
echo "exported $# posts to $file"
