#!/bin/bash

wasm-pack build --target bundler um_wasm/
wasm-pack build --target nodejs -d pkg_node um_wasm/
