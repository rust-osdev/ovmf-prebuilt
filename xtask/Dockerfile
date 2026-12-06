FROM docker.io/debian:trixie-slim

RUN apt-get update && apt-get install -y \
    g++ \
    gcc \
    gcc-aarch64-linux-gnu \
    git \
    make \
    mono-complete \
    python3 \
    python3-dev \
    python3-venv \
    rustup \
    unzip \
    uuid-dev \
    wget \
    xz-utils

RUN rustup install 1.96
# edk2-pytool-extensions checks for cargo-make. Use the prebuilt release
# binary, since compiling it takes about two minutes.
RUN wget -q https://github.com/sagiegurari/cargo-make/releases/download/0.37.24/cargo-make-v0.37.24-x86_64-unknown-linux-gnu.zip
RUN echo "92a663fe3eeae741c17788202937f2e2f3f7effa2669f733f4d6a1659954288b  cargo-make-v0.37.24-x86_64-unknown-linux-gnu.zip" | sha256sum --check
RUN unzip -j cargo-make-v0.37.24-x86_64-unknown-linux-gnu.zip '*/cargo-make' -d /usr/local/bin

# Use the 2023.09.13 nightly GCC 5 toolchain for RISCV64.
RUN wget -q -O gcc-riscv.tar.xz https://github.com/riscv-collab/riscv-gnu-toolchain/releases/download/2025.09.28/riscv64-elf-ubuntu-22.04-gcc-nightly-2025.09.28-nightly.tar.xz
RUN echo "0ecaa2a242d39c84e5f0aef33a771a93e5b89c4833b5ff87d5604008f34a068b gcc-riscv.tar.xz" | sha256sum --check
RUN tar -C /opt -xf gcc-riscv.tar.xz

# Use the LoongArch64 cross toolchain for building LoongArch64 code. 
RUN wget https://github.com/loongson/build-tools/releases/download/2025.08.08/x86_64-cross-tools-loongarch64-binutils_2.45-gcc_15.1.0.tar.xz
RUN echo "f1628eda43d679ab9afd98cec33789545c85691984804ca992cadd125ed112c6  x86_64-cross-tools-loongarch64-binutils_2.45-gcc_15.1.0.tar.xz" | sha256sum --check
RUN mkdir /opt/loongarch64_cross-toolchain/
RUN tar -vxf x86_64-cross-tools-loongarch64-binutils_2.45-gcc_15.1.0.tar.xz -C /opt/loongarch64_cross-toolchain/

# Use git rather than a release tarball, since the tarball is missing
# submodules.
ARG git_tag
RUN git clone --branch "${git_tag}" https://github.com/tianocore/edk2.git
WORKDIR /edk2
RUN git submodule update --init

# Clone edk2-platforms for IntelSiliconPkg
# Note: edk2-platforms has no stable tags, using commit from edk2-stable202511 release timeframe (2025-11-21)
# Pinned to commit: 1e64c1109ae2ac0185351e8d0c19732970d4fecf (latest before 2025-11-22)
RUN git clone https://github.com/tianocore/edk2-platforms.git /edk2-platforms && \
    cd /edk2-platforms && \
    git checkout 1e64c1109ae2ac0185351e8d0c19732970d4fecf

RUN ln -s /edk2-platforms/Silicon /edk2/Silicon && \
    ln -s /edk2-platforms/Silicon/Intel/IntelSiliconPkg /edk2/IntelSiliconPkg

# Set up deps.
RUN python3 -m venv venv
# pylibfdt (required up to edk2-stable202608) is built from source and
# fails with SWIG >= 4.5, which removed the Python 2 C API macros it uses.
# PIP_CONSTRAINT also applies to pip's isolated build environments.
RUN echo 'swig<4.5' > /pip-constraints.txt
RUN . venv/bin/activate && PIP_CONSTRAINT=/pip-constraints.txt pip install -r pip-requirements.txt --upgrade
ENV toolchain=GCC
RUN . venv/bin/activate && python BaseTools/Edk2ToolsBuild.py -t "${toolchain}"

# sed also succeeds if the anchor line is missing, so check that the driver
# was added. Otherwise, the release would silently lack VT-d support.
RUN sed -i '/\[Components\]/a \  Silicon/Intel/IntelSiliconPkg/Feature/VTd/IntelVTdDxe/IntelVTdDxe.inf' \
    /edk2/OvmfPkg/OvmfPkgX64.dsc && \
    grep -q IntelVTdDxe/IntelVTdDxe.inf /edk2/OvmfPkg/OvmfPkgX64.dsc

# Place after AcpiTableDxe since VTdDxe depends on ACPI tables (DMAR)
RUN sed -i '/INF  MdeModulePkg\/Universal\/Acpi\/AcpiTableDxe\/AcpiTableDxe.inf/a \  INF  Silicon/Intel/IntelSiliconPkg/Feature/VTd/IntelVTdDxe/IntelVTdDxe.inf' \
    /edk2/OvmfPkg/OvmfPkgX64.fdf && \
    grep -q IntelVTdDxe/IntelVTdDxe.inf /edk2/OvmfPkg/OvmfPkgX64.fdf

# Build options.
ENV common_build_opt="BLD_*_NETWORK_HTTP_ENABLE=1 BLD_*_NETWORK_TLS_ENABLE=1"
ENV tpm_build_opt="BLD_*_TPM1_ENABLE=1 BLD_*_TPM2_ENABLE=1"

# Build AARCH64.
ENV GCC_AARCH64_PREFIX="/usr/bin/aarch64-linux-gnu-"
ENV build_target=RELEASE
ENV stuart_opts="-c ArmVirtPkg/PlatformCI/QemuBuild.py -a AARCH64 Target=${build_target} TOOL_CHAIN_TAG=${toolchain} ${common_build_opt}"
RUN . venv/bin/activate && stuart_setup ${stuart_opts} && stuart_update ${stuart_opts} && stuart_build ${stuart_opts}

# Build RiscV.
ENV GCC_RISCV64_PREFIX="/opt/riscv/bin/riscv64-unknown-elf-"
ENV build_target=RELEASE
ENV stuart_opts="-c OvmfPkg/PlatformCI/QemuBuild.py -a RISCV64 Target=${build_target} TOOL_CHAIN_TAG=${toolchain} ${common_build_opt}"
RUN . venv/bin/activate && stuart_setup ${stuart_opts} && stuart_update ${stuart_opts} && stuart_build ${stuart_opts}

# Build X64.
ENV PACKAGES_PATH="/edk2:/edk2-platforms"
ENV stuart_opts="-c OvmfPkg/PlatformCI/PlatformBuild.py -a X64 Target=${build_target} TOOL_CHAIN_TAG=${toolchain} ${common_build_opt} ${tpm_build_opt}"
RUN . venv/bin/activate && stuart_setup ${stuart_opts} && stuart_update ${stuart_opts} && stuart_build ${stuart_opts}

# Build LoongArch64.
ENV GCC_LOONGARCH64_PREFIX="/opt/loongarch64_cross-toolchain/cross-tools/bin/loongarch64-unknown-linux-gnu-"
ENV build_target=RELEASE
ENV stuart_opts="-c OvmfPkg/PlatformCI/QemuBuild.py -a LOONGARCH64 Target=${build_target} TOOL_CHAIN_TAG=${toolchain} ${common_build_opt}"
RUN . venv/bin/activate && stuart_setup ${stuart_opts} && stuart_update ${stuart_opts} && stuart_build ${stuart_opts}

# Create the output bin dir.
ARG bin_dir
RUN mkdir "${bin_dir}"
RUN mkdir "${bin_dir}"/aarch64
RUN mkdir "${bin_dir}"/riscv64
RUN mkdir "${bin_dir}"/x64
RUN mkdir "${bin_dir}"/loongarch64

# Copy AARCH64 files to bin dir.
ENV aarch64_build="Build/ArmVirtQemu-AArch64/${build_target}_${toolchain}"
RUN cp "${aarch64_build}/FV/QEMU_EFI.fd" "${bin_dir}"/aarch64/code.fd
RUN cp "${aarch64_build}/FV/QEMU_VARS.fd" "${bin_dir}"/aarch64/vars.fd
RUN cp "${aarch64_build}/AARCH64/Shell.efi" "${bin_dir}"/aarch64/shell.efi
# QEMU requires the AARCH64 files to be exactly 64MiB, so expand with zeroes.
RUN truncate --size=64MiB "${bin_dir}"/aarch64/code.fd
RUN truncate --size=64MiB "${bin_dir}"/aarch64/vars.fd

# Copy Riscv files to bin dir.
ENV riscv_build="Build/RiscVVirtQemu/${build_target}_${toolchain}"
RUN cp "${riscv_build}/FV/RISCV_VIRT_CODE.fd" "${bin_dir}"/riscv64/code.fd
RUN cp "${riscv_build}/FV/RISCV_VIRT_VARS.fd" "${bin_dir}"/riscv64/vars.fd
RUN cp "${riscv_build}/RISCV64/Shell.efi" "${bin_dir}"/riscv64/shell.efi
# QEMU requires the RISCV64 files to be exactly 32MiB, so expand with zeroes.
RUN truncate --size=32MiB "${bin_dir}"/riscv64/code.fd
RUN truncate --size=32MiB "${bin_dir}"/riscv64/vars.fd

# Copy X64 files to bin dir.
ENV x64_build="Build/OvmfX64/${build_target}_${toolchain}"
RUN cp "${x64_build}/FV/OVMF_CODE.fd" "${bin_dir}"/x64/code.fd
RUN cp "${x64_build}/FV/OVMF_VARS.fd" "${bin_dir}"/x64/vars.fd
RUN cp "${x64_build}/X64/Shell.efi" "${bin_dir}"/x64/shell.efi

# Copy LoongArch64 files to bin dir.
ENV loongarch64_build="Build/LoongArchVirtQemu/${build_target}_${toolchain}"
RUN cp "${loongarch64_build}/FV/QEMU_EFI.fd" "${bin_dir}"/loongarch64/code.fd
RUN cp "${loongarch64_build}/FV/QEMU_VARS.fd" "${bin_dir}"/loongarch64/vars.fd
RUN cp "${loongarch64_build}/LOONGARCH64/Shell.efi" "${bin_dir}"/loongarch64/shell.efi

# Create the compressed tarball of the bin dir.
RUN tar cf "${bin_dir}.tar" "${bin_dir}"
RUN xz "${bin_dir}.tar"
