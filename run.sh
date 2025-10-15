#!/bin/bash

cargo build --release

time ./target/release/parallel
time ./target/release/create_functions
time ./target/release/test_functions
