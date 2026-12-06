#!/usr/bin/env bash
set -e

function usage {
    printf 'Usage: pactool.sh <command>\nWhere <command> is\n\tgenerate - (re)generate all PACs from their respective SVD source files.\n\tpublish  - (re)publish all PACs to crates.io.\n'
}

function generate {
    # Parse any args
    while [[ $# -gt 0 ]]
    do
        key="$1"
        case $key in
            *)
                INPUT_SVD="$1"
                shift
                break   # The rest of the args will go to the handler
                ;;
        esac
    done

    if [ "$(which svd2rust)" == "" ]; then
        cargo install svd2rust --version 0.27.2
    fi

    if [ "$(which form)" == "" ]; then
        cargo install form --version 0.10.0
    fi

    TOP="${PWD}"

    #
    # Run through a first pass and create skeleton PAC crates for any that are missing.
    #
    svds=()
    if [ "${INPUT_SVD}" != "" ]; then
        # Process the specific svds given
        while IFS='' read -r line; do svds+=("$line"); done < <(find "${TOP}/svd" -name "${INPUT_SVD}")
    elif [ "${FORCE}" == "true" ]; then
        # If forced, process all SVD files
        while IFS='' read -r line; do svds+=("$line"); done < <(find "${TOP}/svd" -name '*.svd')
    else
        # Only process SVDs that git says are new or changed.
        while IFS=$'\n' read -r line; do svds+=("$line"); done < <(git status --porcelain | grep -e ".svd$" | perl -n -e'/\s*(\S*)\s*(\S+)/ && printf "'"${TOP}"'/%s\n",$2')
    fi

    for svd in "${svds[@]}"; do
        echo "Processing: ${svd}..."
        CHIP=$(basename "${svd}" .svd)
        chip=$(echo "${CHIP}" | tr '[:upper:]' '[:lower:]')
        xsl=svd/devices/${chip}.xsl

        # If the xsl doesn't exist, create one from a template.
        if [ ! -f "${xsl}" ]; then
            cat > "${xsl}" <<-EOF
<?xml version="1.0" encoding="utf-8"?>
<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
<xsl:include href="include/common.xsl"/>
</xsl:stylesheet>
EOF
        fi

        # if the output directory doesn't exist, create one from a template.
        if [ ! -d "${TOP}/pac/${chip}" ]; then
            # Make the PAC directory (and ./src subdirectory)
            mkdir -p "${TOP}/pac/${chip}/src"
            # Create an empty lib.rs
            touch "${TOP}/pac/${chip}/src/lib.rs"
            # Create a Cargo.toml from a template.
            cat > "${TOP}/pac/${chip}/Cargo.toml" <<-EOF
[package]
authors = ["John Terrell <john@coolpeoplenetworks.com>", "Jacob Alexander <haata@kiibohd.com>"]
categories = ["embedded", "hardware-support", "no-std"]
description = "Peripheral access crate for the ${CHIP} microcontroller"
keywords = ["arm", "cortex-m", "${chip}", "svd2rust"]
license = "MIT OR Apache-2.0"
name = "${chip}-pac"
repository = "https://github.com/atsam-rs/atsam-pac"
version = "0.1.0"
edition = "2021"

[dependencies]
cortex-m = "0.7.7"
critical-section = { version = "1.2.0", optional = true }
vcell = "0.1.3"

[dependencies.cortex-m-rt]
optional = true
version = "0.7.3"

[features]
rt = ["cortex-m-rt/device"]
critical-section = ["dep:critical-section"]

[package.metadata.docs.rs]
features = ["rt"]
EOF
            if [[ "${CHIP}" == ATSAM4C* ]]; then
                perl -ni -e 'print unless /^critical-section = /' "${TOP}/pac/${chip}/Cargo.toml"
            fi
        fi
    done

    #
    # Create the crates using svd2rust
    #
    for svd in "${svds[@]}"; do
        CHIP=$(basename "${svd}" .svd)
        chip=$(echo "${CHIP}" | tr '[:upper:]' '[:lower:]')
        xsl=svd/devices/${chip}.xsl

        pushd "${TOP}/pac/${chip}"

        xsltproc "${TOP}/${xsl}" "${svd}" | svd2rust

        rm -rf src/
        form -i lib.rs -o src
        rm lib.rs
        cargo fmt
        # svd2rust 0.27.2 emits lint attributes that current Rust has removed.
        perl -ni -e 'print unless /^#!\[deny\((no_mangle_generic_items|private_in_public)\)\]$/' src/lib.rs
        if [[ "${CHIP}" == ATSAM4C* ]]; then
            # Each core boots its own image, so the generated singleton cannot guard shared registers.
            perl -0pi -e '
                s/^pub use cortex_m::peripheral::.*\n//gm;
                s/^#\[no_mangle\]\nstatic mut DEVICE_PERIPHERALS: bool = false;\n//m
                    or die "Missing generated peripheral singleton\n";
                my $steal_docs = <<"RUST";
    /// Creates handles to the shared device peripherals.
    ///
    /// # Safety
    ///
    /// The caller must coordinate ownership across both cores and ensure that
    /// no peripheral it uses is accessed through another handle.
RUST
                s{(^impl Peripherals \{\n).*?(^    #\[inline\]\n    pub unsafe fn steal\(\) -> Self \{\n)        DEVICE_PERIPHERALS = true;\n}
                 {$1$steal_docs$2}ms
                    or die "Missing generated Peripherals implementation\n";
            ' src/lib.rs
        fi
        rustfmt build.rs

        popd
    done
}

function publish {
    echo "Getting list of crates to pass to cargo smart-release..."
    echo "Add --execute to actually publish the crates."
    crates=($(ls pac | awk '{print $0"-pac"}'))
    cargo smart-release -u ${crates[@]} $@
}

#
# Parse arguments
#
COMMAND=""
while [[ $# -gt 0 ]]
do
    key="$1"
    case $key in
        -f|--force)
            FORCE=true
            shift
            ;;
        *)
            COMMAND="$1"
            shift
            break   # The rest of the args will go to the handler
            ;;
    esac
done

#
# If no argument specified, print usage info and exit.
#
if [ "${COMMAND}" == "" ]; then
    usage
    exit 1
fi

#
# Handle any commands
#
case ${COMMAND} in
    help)
        usage
        ;;
    generate)
        generate "$@"
        ;;
    publish)
        publish "$@"
        ;;
    *)
        echo "ERROR: Unrecognized command: ${COMMAND}"
        usage
        exit 1
        ;;
esac
