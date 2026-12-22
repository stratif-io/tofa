#!/usr/bin/env bash
# Runs on the server: replaces the running site with a new image, once that image has proved
# that it serves the page.
# usage: replace-site.sh <image>
set -euo pipefail
image="$1"

serves_the_page() {
  for _ in $(seq 20); do
    docker exec "$1" wget -q --spider http://127.0.0.1/index.html 2>/dev/null && return
    sleep 0.5
  done
  echo "$1 does not serve the page" >&2
  return 1
}

trap 'docker rm -f tofa-landing-trial > /dev/null 2>&1' EXIT
docker rm -f tofa-landing-trial > /dev/null 2>&1 || true
docker run -d --name tofa-landing-trial "$image" > /dev/null
serves_the_page tofa-landing-trial

docker rm -f tofa-landing > /dev/null 2>&1 || true
docker run -d --name tofa-landing --network stratifio-net --restart unless-stopped "$image" > /dev/null
serves_the_page tofa-landing

# Only the images of this site: the server runs others.
docker image prune -af --filter label=io.stratif.site=tofa
