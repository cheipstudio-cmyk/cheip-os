#!/bin/sh
# Serve only firmware already supplied by the matching read-only vendor image.
while true; do
    for entry in /sys/class/firmware/* /sys/class/firmware/.bin; do
        [ -e "$entry/loading" ] || continue
        name=${entry##*/}
        name=$(printf '%s' "$name" | tr '!' '/')
        case "/$name/" in
            *'/../'*|*'//'*) continue ;;
        esac
        fw=
        case "$name" in
            .bin|focaltech-ft8756.bin) fw=/android/vendor/firmware/focaltech-ft8756-0e-01-sofiar.bin ;;
            *)
                for base in /android/vendor/firmware /android/vendor/firmware_mnt/image; do
                    [ -f "$base/$name" ] && fw="$base/$name" && break
                done
                ;;
        esac
        [ -n "$fw" ] && [ -f "$fw" ] || continue
        echo 1 > "$entry/loading" || continue
        if cat "$fw" > "$entry/data"; then
            echo 0 > "$entry/loading"
            echo "Served vendor firmware: $name"
        else
            echo -1 > "$entry/loading"
        fi
    done
    sleep 1
done
