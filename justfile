build mode="":
  cargo build --{{mode}}

run:
  cargo run

debug level="debug" $argument="":
  @NMRS_LOG={{level}} cargo run -- $argument
  @bat ~/.cache/nmrs-tui/nmrs-tui.log

# Start virtual Wi-Fi test networks standalone (Ctrl+C cleans up)
virtual-wifi action="run":
  sudo ./scripts/virtual-wifi.sh {{action}}

# Run debug TUI with virtual Wi-Fi test networks (Open, WPA2, WPA3, EAP, Captive Portal)
debug-virtual level="debug" $argument="":
  #!/usr/bin/env bash
  set -euo pipefail
  trap 'sudo ./scripts/virtual-wifi.sh stop' EXIT
  sudo ./scripts/virtual-wifi.sh start
  NMRS_LOG={{level}} cargo run -- $argument || true
  bat ~/.cache/nmrs-tui/nmrs-tui.log

check:
  cargo check

test:
  cargo test --all-targets --all-features

package:
  cargo package

publish:
  cargo publish

release level="patch":
  cargo release {{level}} --execute

fmt:
  cargo fmt --all

fmt-check:
  cargo fmt --all -- --check

lint:
  cargo clippy --all-targets --all-features -- -D warnings

ci: fmt-check lint test
