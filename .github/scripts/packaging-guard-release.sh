#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-only
# The guard of a release build: a tag that is published must be a release-please tag of this
# product on main, at a release commit. A trial (no tag) runs on any ref.
#
#   packaging-guard-release.sh
#
# Reads from the environment:
#   INPUT_PRODUCT  the product to build: all, raul or nvengine; empty means all
#   INPUT_TAG      the release-please tag, for example raul-v0.1.0; empty means a trial
#   INPUT_PUBLISH  "true" when the packages go to the release; empty or "false" for a trial
#   GITHUB_REF     the ref the run is on (set by GitHub)
#
# Writes to GITHUB_OUTPUT:
#   products       the products to build, separated by spaces
#   products-json  the same as a JSON array, for the matrices of the build jobs
#   macos-targets-json  one row per product and macOS target, as a JSON array
#   tag            the tag, empty for a trial
#   publish        "true" or "false"
#   trial          "true" or "false"
#
# Errors go to standard error, where the log shows them; only results go to GITHUB_OUTPUT.
# When the workflow is started by a push, every input is empty: a trial of everything.
set -eu

fail() { echo "::error::$*" >&2; exit 1; }

product_input="${INPUT_PRODUCT:-}"
tag="${INPUT_TAG:-}"
publish="${INPUT_PUBLISH:-false}"
trial=false

# A choice input has one of these values; a push has none, and so has an empty dispatch.
case "$product_input" in
    ""|all) want="raul nvengine" ;;
    raul|nvengine) want="$product_input" ;;
    *) fail "no product $product_input; choose all, raul or nvengine" ;;
esac

if [ -z "$tag" ]; then
    # A trial: no tag, no publish, any ref. A push lands here too.
    trial=true
    publish=false
    products="$want"
else
    # A tagged build. When it publishes, the ref must be main.
    if [ "$publish" = "true" ]; then
        [ "${GITHUB_REF:-}" = "refs/heads/main" ] \
            || fail "a publish runs on refs/heads/main, not ${GITHUB_REF:-nothing}; start it with --ref main"
    fi
    # The tag has exactly the form <product>-vX.Y.Z.
    case "$tag" in
        raul-v*) tag_product=raul ;;
        nvengine-v*) tag_product=nvengine ;;
        *) fail "not a release-please tag of this repository: $tag (want <product>-vX.Y.Z)" ;;
    esac
    version="${tag#*-v}"
    printf '%s' "$version" | grep -qE '^[0-9]+\.[0-9]+\.[0-9]+$' \
        || fail "the tag $tag does not have the form <product>-vX.Y.Z"
    # The product input, when it names one, must agree with the tag.
    case "$product_input" in
        ""|all) ;;
        "$tag_product") ;;
        *) fail "the tag $tag is not of the product $product_input" ;;
    esac
    products="$tag_product"
    # The tag must sit on main.
    git merge-base --is-ancestor "refs/tags/$tag" refs/remotes/origin/main 2>/dev/null \
        || fail "the tag $tag is not on main"
    # The commit of the tag must be a release commit. The pattern
    # ^chore(\([a-z-]+\))?: release  fits both "chore: release …" and
    # "chore(<scope>): release …". The title cannot be held against the version of the tag, as
    # nv-rs does: the products share one release pull request, titled "chore: release main"
    # (release-please-config.json). packaging-version.sh holds the tag against version.txt.
    subject="$(git log -1 --format=%s "refs/tags/$tag")"
    printf '%s' "$subject" | grep -qE '^chore(\([a-z-]+\))?: release ' \
        || fail "the commit of $tag is not a release commit: $subject"
fi

# Only results go to GITHUB_OUTPUT from here on.
{
    echo "products=$products"
    echo "tag=$tag"
    echo "publish=$publish"
    echo "trial=$trial"
} >> "$GITHUB_OUTPUT"

# The products as a JSON array, for the matrices of the build jobs.
products_json="["
first=true
for p in $products; do
    $first || products_json="$products_json,"
    products_json="$products_json\"$p\""
    first=false
done
products_json="$products_json]"
echo "products-json=$products_json" >> "$GITHUB_OUTPUT"

# The macOS targets of each product: two builds each, joined with lipo. Both programs of
# the package raul (the command line and the window) are built for both processors.
targets_json="["
first=true
for p in $products; do
    for t in aarch64-apple-darwin x86_64-apple-darwin; do
        $first || targets_json="$targets_json,"
        targets_json="$targets_json{\"product\":\"$p\",\"target\":\"$t\"}"
        first=false
    done
done
targets_json="$targets_json]"
echo "macos-targets-json=$targets_json" >> "$GITHUB_OUTPUT"
