#!/bin/bash

cargo metadata --format-version 1 --no-deps --manifest-path ../Cargo.toml \
    | python3 -c 'import json, os, sys; [print(package["name"], os.path.dirname(package["manifest_path"])) for package in json.load(sys.stdin)["packages"]]' \
    | while read -r package directory; do
        INPUT_DIR="$directory/assets/models/"
        OUTPUT_DIR="../target/generated/prebuild/$package/models/"

        if [ -d "$INPUT_DIR" ]; then
            blender -b -P "./blend_to_gltf.py" -- --input "$INPUT_DIR" --output "$OUTPUT_DIR" | grep "^>>"
        fi
    done
