use crate::Source;

#[allow(missing_docs)]
impl Source {
    pub const EDK2_STABLE202408_R1: Self = Self {
        tag: "edk2-stable202408-r1",
        sha256: "63a9217ddd51fa45d0a89fd83c483cc971765de6bb08e83cf70836b0baff0d48",
    };

    pub const EDK2_STABLE202408_01_R1: Self = Self {
        tag: "edk2-stable202408.01-r1",
        sha256: "1b4c7d7603517482a3c4461ba43044c4c7e0a7930274d77eb19600b7dcd9b838",
    };

    pub const EDK2_STABLE202411_R1: Self = Self {
        tag: "edk2-stable202411-r1",
        sha256: "963fc6cef6a0560cec97381ed22a7d5c76f440c8212529a034cb465466cd57cc",
    };

    pub const EDK2_STABLE202502_R1: Self = Self {
        tag: "edk2-stable202502-r1",
        sha256: "6d6122e88cdc09e1ffafb6a39fbdbfba668a6ded3f2a032b2cd6c0b7ff6d69df",
    };

    pub const EDK2_STABLE202502_R2: Self = Self {
        tag: "edk2-stable202502-r2",
        sha256: "dd59d3d52f0a643f07a488f80ab40f89c30f360999d98cdffb30e1eba5476641",
    };

    pub const EDK2_STABLE202505_R1: Self = Self {
        tag: "edk2-stable202505-r1",
        sha256: "7535021dc7f98453803cefcade59e839e9f559274493d681fec7b19219081e29",
    };

    pub const EDK2_STABLE202505_R2: Self = Self {
        tag: "edk2-stable202505-r2",
        sha256: "ed4e5502dc6b4e1d524929b27b274f9d6e2581a4179612b5628de9660008c8e0",
    };

    pub const EDK2_STABLE202508_R1: Self = Self {
        tag: "edk2-stable202508-r1",
        sha256: "e461e2f0a43092ef9d29996ba0f8c05de097223791c33f5ff61a7e1ea12e6dac",
    };

    pub const EDK2_STABLE202511_R1: Self = Self {
        tag: "edk2-stable202511-r1",
        sha256: "79841c5dcac6d4bb71ead5edb6ca2a251237330be3c0b166bdc8a8fec0ce760d",
    };

    pub const EDK2_STABLE202511_R2: Self = Self {
        tag: "edk2-stable202511-r2",
        sha256: "5caf1ad39898e786f0fee27f27fc4b7f90ce1beb1af8f60e27777ebdd6a775cb",
    };

    pub const EDK2_STABLE202602_R1: Self = Self {
        tag: "edk2-stable202602-r1",
        sha256: "d4621f6013b1c6b36e9aa17dafb48458e5499392f9abbb1d11d719725b2ebc35",
    };

    pub const EDK2_STABLE202605_R1: Self = Self {
        tag: "edk2-stable202605-r1",
        sha256: "8ae4d2d73161cc2335f5675d3b8b6edfa0642301679764a246940488ea3ce20d",
    };

    pub const EDK2_STABLE202608_R1: Self = Self {
        tag: "edk2-stable202608-r1",
        sha256: "596aca6b189199f0f567d3f4b09b7209c6e3016e6a36667ecf5b1db1b3c0aa8f",
    };

    pub const EDK2_STABLE202611_R1: Self = Self {
        tag: "edk2-stable202611-r1",
        sha256: "b8d88df5e1e8c485b133e704bb8c2bf73b054fb721de6832e8f926319a923554",
    };

    /// Latest release tag.
    ///
    /// Note that this is not necessarily the latest prebuilt available
    /// from the git repo.
    pub const LATEST: Self = Self::EDK2_STABLE202611_R1;
}
