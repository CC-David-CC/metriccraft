# Compatibility patches

These packages are pinned in the root Cargo manifest until released dependencies supply equivalent functionality. Each directory retains the source licence notices. The checksums below identify the original crates.io archives, before the local compatibility changes.

| Source archive | SHA-256 |
| --- | --- |
| sad-chrono 0.4.48 | `40c1e965d1127356b9a8fd1ab666b2d5300e2ec4b913170c3da74d6f8a1e52b2` |
| accesskit_atspi_common 0.18.1 | `1e8c61bee90b42a772d39d06a740207dc71a4e780004ace1db8d99fb1baaa954` |
| accesskit_unix 0.21.1 | `b016ca8db0ea0ea2ceff29a9d6240391492d960716aa471967c00e8cc8cb197c` |
| atspi 0.29.0 | `c77886257be21c9cd89a4ae7e64860c6f0eefca799bb79127913052bd0eefb3d` |
| atspi-common 0.13.0 | `20c5617155740c98003016429ad13fe43ce7a77b007479350a9f8bf95a29f63d` |
| atspi-proxies 0.13.0 | `2230e48787ed3eb4088996eab66a32ca20c0b67bbd4fd6cdfe79f04f1f04c9fc` |

The maintained sad-chrono release is compatible with Arrow's Chrono 0.4 types. Its manifest already names the Rust library `chrono`. The package name is set to `chrono` as well, as required for Cargo's transitive patch.
[Maintenance release](https://github.com/sadco-io/sad-chrono/releases/tag/v0.4.48) · [Arrow migration](https://github.com/apache/arrow-rs/issues/9183)

The Linux accessibility packages use the zbus 6 name and wire APIs. zbus runs its own connection tasks, so AccessKit no longer drives an internal zbus executor. The port keeps the existing AT-SPI interface and signal signatures and uses zbus-lockstep 0.8 for the upstream signature tests.
[zbus 6 migration guide](https://z-galaxy.github.io/zbus/upgrading-to-6.html)
