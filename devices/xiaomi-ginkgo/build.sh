#!/bin/sh
# Build the xiaomi-ginkgo kernel and device package with pmbootstrap.
set -eu
pmbootstrap build --arch aarch64 linux-postmarketos-qcom-sm6125 device-xiaomi-ginkgo
