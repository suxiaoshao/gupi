#!/bin/sh
set -eu

if [ -n "${GUPI_TEST_AUTH_ARGV:-}" ]; then
    printf '%s\n' "$@" > "$GUPI_TEST_AUTH_ARGV"
fi
if [ -n "${GUPI_TEST_AUTH_PID:-}" ]; then
    printf '%s' "$$" > "$GUPI_TEST_AUTH_PID"
fi
if [ -n "${GUPI_TEST_AUTH_REPLY_FILE:-}" ]; then
    # The oversized-output test closes stdout before killing the process.
    /bin/cat "$GUPI_TEST_AUTH_REPLY_FILE" || [ -n "${GUPI_TEST_AUTH_PID:-}" ]
else
    printf '%s' "${GUPI_TEST_AUTH_REPLY:-}"
fi
printf '%s' 'fixture-stderr-secret' >&2
if [ -n "${GUPI_TEST_AUTH_PID:-}" ]; then
    exec /bin/sleep 30
fi
exit "${GUPI_TEST_AUTH_EXIT:-0}"
