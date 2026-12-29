#!/bin/bash
# Run from the root of the repo. The one test 15 times and then its whole file, on two cores shared
# with 8 busy loops; then both files on the whole machine.
built=$(timeout 400 cargo test --no-run --test clipart_search --test stock_photo_search 2>&1)
mapfile -t bins < <(grep -o '(target/[^)]*)' <<< "$built" | tr -d '()')
[ "${#bins[@]}" = 2 ] || { echo "not built: $built"; exit 1; }
pids=()
for _ in 1 2 3 4 5 6 7 8; do
    timeout 560 taskset -c 0,1 bash -c 'while :; do :; done' &
    pids+=($!)
done
for bin in "${bins[@]}"; do
    failed=0
    for _ in $(seq 15); do
        timeout 120 taskset -c 0,1 "$bin" the_window_says > /dev/null 2>&1 || failed=$((failed + 1))
    done
    echo "$bin: $failed of 15 failed under load"
    timeout 200 taskset -c 0,1 "$bin" 2>&1 | grep -E 'FAILED|panicked|test result'
done
kill "${pids[@]}"
echo "On the whole machine:"
for bin in "${bins[@]}"; do timeout 200 "$bin" 2>&1 | grep -E 'FAILED|panicked|test result'; done
uptime
