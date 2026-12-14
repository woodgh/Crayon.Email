#!/bin/sh
# Run in the directory of the existing Crayon Email VPS Compose project.
set -eu
image=ghcr.io/woodgh/crayon.email:latest
compose_file=${COMPOSE_FILE:-}
if [ -z "$compose_file" ]; then
    for file in compose.yaml compose.yml docker-compose.yaml docker-compose.yml; do
        if [ -f "$file" ]; then compose_file=$file; break; fi
    done
fi
test -n "$compose_file" || { echo 'Run in the installed Compose project directory.' >&2; exit 1; }
current_image=$(docker compose config --images mailserver)
if [ "$current_image" != "$image" ]; then
    echo "Set the mailserver service image to $image in your Compose file first." >&2
    exit 1
fi
docker compose pull mailserver
docker compose up -d --no-deps --no-build --pull never --wait mailserver
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# Connect to the existing NPM network. An optional override keeps the alias across recreations.
proxy=$(docker ps --format '{{.ID}} {{.Image}}' | awk '$2 ~ /(^|\/)jc21\/nginx-proxy-manager([:@]|$)/ || $2 ~ /^jc21\/nginx-proxy-manager([:@]|$)/ {print $1}')
if [ "$(printf '%s\n' "$proxy" | awk 'NF{n++} END{print n+0}')" = 1 ]; then
    networks=$(docker inspect -f '{{range $n,$v := .NetworkSettings.Networks}}{{println $n}}{{end}}' "$proxy" | awk 'NF && $0!="bridge" && $0!="host" && $0!="none"')
    network=${NPM_NETWORK:-}
    if [ -z "$network" ] && [ "$(printf '%s\n' "$networks" | awk 'NF{n++} END{print n+0}')" = 1 ]; then network=$networks; fi
    if [ -n "$network" ] && printf '%s\n' "$networks" | grep -Fxq -- "$network"; then
        case "$network" in *[!a-zA-Z0-9_.-]*) exit 1;; esac
        if [ ! -e compose.override.yaml ] && [ ! -e compose.override.yml ] && [ ! -e docker-compose.override.yml ] && [ ! -e docker-compose.override.yaml ] && [ -z "${COMPOSE_FILE:-}" ]; then
            cat > "$work/proxy.yaml" <<YAML
services:
  mailserver:
    networks:
      default: {}
      dashboard_proxy:
        aliases: [crayon-mail-dashboard]
networks:
  dashboard_proxy:
    external: true
    name: "$network"
YAML
            docker compose -f "$compose_file" -f "$work/proxy.yaml" config --quiet
            (set -C; cat "$work/proxy.yaml" > compose.override.yaml)
            docker compose up -d --no-build --pull never --wait mailserver
            echo 'Nginx Proxy Manager: forward the dashboard hostname to https://crayon-mail-dashboard:8443.'
        else
            echo 'Existing Compose overrides preserved. Check that NPM and mailserver share a Docker network.'
        fi
    else
        echo 'To configure proxy networking, rerun with NPM_NETWORK set to the NPM network name.'
    fi
else
    echo 'NPM could not be uniquely identified. Configure your proxy upstream manually.'
fi
port=$(docker compose port mailserver 8443 | head -1 | awk -F: '{print $NF}')
curl -kfsS --max-time 5 "https://127.0.0.1:$port/dashboard" -o /dev/null
echo 'Dashboard is ready locally at /dashboard. For first setup, paste the one-time token into the form.'
