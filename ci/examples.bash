#!/usr/bin/bash

# fail fast
#
set -e

# print each command before it's executed
#
set -x

# The chat example: a server and a client for wasm, each a crate of its own.
#
cd examples/chat/chat_server
cargo build

cd ../chat_client
cargo build --target wasm32-unknown-unknown
