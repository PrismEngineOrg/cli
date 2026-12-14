# Supported Platforms

| CLI Key | Directory Name | Repository | Toolchain / SDK |
| --- | --- | --- | --- |
| `desktop` | `Desktop` | `desktop.git` | CMake, Ninja, GCC/G++ |
| `wii` | `Wii` | `wii.git` | devkitPro (`devkitPPC`) |
| `gamecube` | `GameCube` | `gamecube.git` | devkitPro (`devkitPPC`) |
| `wiiu` | `WiiU` | `wiiu.git` | devkitPro (`devkitPPC`) |
| `3ds` | `3DS` | `3ds.git` | devkitPro (`devkitARM`) |
| `nds` | `NDS` | `nds.git` | devkitPro (`devkitARM`) |
| `switch` | `Switch` | `switch.git` | devkitPro (`devkitA64`) |
| `ios` | `iOS` | `ios.git` | Xcode (macOS) |
| `android` | `Android` | `android.git` | Android NDK |

## Installing and Removing Platforms

```sh
# List all platforms and their installation status
prism platform list

# Add a platform
prism platform add switch

# Add a new or custom console by assumed name (clones <name>.git)
prism platform add dreamcast

# Add a platform from a custom Git repository URL
prism platform add ps2 --url https://example.com/my-ps2-backend.git

# Remove a platform
prism platform remove switch
```
