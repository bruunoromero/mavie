#!/usr/bin/env bash
# Deploys files built earlier, together with the app's settings. CI runs this on the main
# branch, with each value in an environment variable (docs/setup.md).
#
# Never print a value or put one on a command line: names only.
set -euo pipefail
cd "$(dirname "$0")/.."

cloudflare=(CLOUDFLARE_API_TOKEN CLOUDFLARE_ACCOUNT_ID)
app=(GOOGLE_CLIENT_ID GOOGLE_CLIENT_SECRET OWNER_EMAIL SESSION_SECRET)

# Shows a message on the run's page as well as in the log.
report() {
  echo "::$1 title=$2::$3"
  if [ -n "${GITHUB_STEP_SUMMARY:-}" ]; then
    printf '### %s\n\n%s\n' "$2" "$3" >>"$GITHUB_STEP_SUMMARY"
  fi
}

missing=()
for name in "${cloudflare[@]}" "${app[@]}"; do
  # Copying a value often brings a space or a line break along.
  value="${!name:-}"
  value="${value#"${value%%[![:space:]]*}"}"
  value="${value%"${value##*[![:space:]]}"}"
  export "$name=$value"
  [ -n "$value" ] || missing+=("$name")
done
if [ ${#missing[@]} -gt 0 ]; then
  list=$(printf '%s, ' "${missing[@]}")
  list=${list%, }
  report warning "Not deployed" "These repository secrets are missing: $list. Add them as docs/setup.md says, then run this workflow again."
  exit 0
fi

# Mistakes that would deploy an app nobody can sign in to. The Worker's own rules are in
# backend/src/auth/settings.rs.
wrong=()
[[ $CLOUDFLARE_ACCOUNT_ID =~ ^[0-9a-f]{32}$ ]] || wrong+=("CLOUDFLARE_ACCOUNT_ID must be 32 letters and digits.")
[[ $GOOGLE_CLIENT_ID == *.apps.googleusercontent.com ]] || wrong+=("GOOGLE_CLIENT_ID must end in .apps.googleusercontent.com.")
[[ $OWNER_EMAIL == *@* ]] || wrong+=("OWNER_EMAIL must be an email address.")
[ ${#SESSION_SECRET} -ge 32 ] || wrong+=("SESSION_SECRET must have at least 32 characters.")
if [ ${#wrong[@]} -gt 0 ]; then
  report error "Not deployed" "Some repository secrets look wrong. ${wrong[*]} Replace them as docs/setup.md says, then run this workflow again."
  exit 1
fi

# The settings go in the same upload as the code, through a pipe, so there is never a
# version without them nor a file to clean up. Wrangler doesn't get them as variables,
# because it passes its own on to the programs it starts.
hide=()
for name in "${app[@]}"; do hide+=(-u "$name"); done
# shellcheck disable=SC2016 # $ENV belongs to jq
jq -n '$ENV | with_entries(select(IN(.key; $ARGS.positional[])))' --args "${app[@]}" |
  env "${hide[@]}" MAVIE_PREBUILT=true WRANGLER_SEND_METRICS=false \
    node_modules/.bin/wrangler deploy --secrets-file /dev/stdin "$@"

report notice "Deployed" "The app is live. This version may take a few minutes to appear."
