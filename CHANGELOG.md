# Changelog
All notable changes to the `nmrs-tui` crate will be documented in this file.

## [Unreleased]
## [0.2.0] - 2026-12-18

### Added
- Password horizontal scrolling when its to long ([27f158d](https://github.com/y2w8/nmrs-tui/commit/27f158d9fd0267e460f9ffd743e890c83f121e79)), by @y2w8
- Status bar (#26) ([ec65b64](https://github.com/y2w8/nmrs-tui/commit/ec65b64a394bc9f165cade3b5b3ff6340cb3d62f)), by @y2w8
- Show per-device security and sort networks and devices ([5a08c36](https://github.com/y2w8/nmrs-tui/commit/5a08c36f973dda5e06964140877f38ef6b117e9a)), by @y2w8
- Add WPA-Enterprise popup and captive portal detection ([1053e76](https://github.com/y2w8/nmrs-tui/commit/1053e76b4a078c8e8a5a2755c72f047c2f67c344)), by @y2w8
- Show item number in tabs border ([6caefae](https://github.com/y2w8/nmrs-tui/commit/6caefaecb2c48102550ae0019fdb23247867ab68)), by @y2w8


### Fixed
- Disconnect & connect for multiple devices ([5e287e2](https://github.com/y2w8/nmrs-tui/commit/5e287e22debc7dead5d833c89f5f6c82a7601eb6)), by @y2w8
- Config loading / merging ([9ed42e0](https://github.com/y2w8/nmrs-tui/commit/9ed42e07f43937d15b1fa156f88df55a446f5dcc)), by @y2w8
- Use with_context in logger & log_path fallback to cwd (real cwd) ([aa3852e](https://github.com/y2w8/nmrs-tui/commit/aa3852e9aec1e621c2f5f1e7110701e4c97c1abb)), by @y2w8
- Initialized logger at first ([4f49d24](https://github.com/y2w8/nmrs-tui/commit/4f49d245d087344fd6bc549ebcf495df93b0aae4)), by @y2w8
- Hide input value & include hidden in set() function ([b52bcf5](https://github.com/y2w8/nmrs-tui/commit/b52bcf5bacfafa908871aca3b78d921372f7f6ef)), by @y2w8
- Update Cargo deps and audit check ([193250b](https://github.com/y2w8/nmrs-tui/commit/193250b218c1af07e4942f0838bbaeff0cceada6)), by @y2w8
- Box<ConnectionError> and use fix subtracting panic ([a65d4db](https://github.com/y2w8/nmrs-tui/commit/a65d4db4c4f35f3aa2512f0cc3789abcaac26ed7)), by @y2w8
- Clamp x,y in anchor rect & print error when window is to small ([77345fc](https://github.com/y2w8/nmrs-tui/commit/77345fc3fa828be7a0a1f76d457261526b58b6ed)), by @y2w8
- Use network_events() instead of monitor_network_changes() to update networks ([a0b77a6](https://github.com/y2w8/nmrs-tui/commit/a0b77a65f0c97b5afaaf8f067f618448def500fa)), by @y2w8
- Clones per frame ([1a3f868](https://github.com/y2w8/nmrs-tui/commit/1a3f868dbe690031b286d2dc0259b414e3fe9d9e)), by @y2w8
- Return error when --config failed ([20030ac](https://github.com/y2w8/nmrs-tui/commit/20030ac08fdf3cda1f643a242f04ef52d4349ce3)), by @y2w8
- Sending SetStatus twice ([225f1b3](https://github.com/y2w8/nmrs-tui/commit/225f1b3ab448370a800ba4bba768e9203044aea0)), by @y2w8


### Other
- Cleaner code ([e1894c6](https://github.com/y2w8/nmrs-tui/commit/e1894c67bca5eb79f0fea82f8629b57c13cde3b2)), by @y2w8
- Code simplification ([a80e4ce](https://github.com/y2w8/nmrs-tui/commit/a80e4ce5cca77fce45de9cadce77601f07f96517)), by @y2w8
- Refactor UI Tabs, Popups, and Events ([d157a18](https://github.com/y2w8/nmrs-tui/commit/d157a18bd5fc6a86092c926fe4e32e16a7fef4aa)), by @y2w8
- Git-cliff ([69b0b7c](https://github.com/y2w8/nmrs-tui/commit/69b0b7c49fa7f696807ace5e0ba443c0aadbe1fc)), by @y2w8
- Network changes monitor ([11f69b4](https://github.com/y2w8/nmrs-tui/commit/11f69b4d73a6ca74938edc40c49e04f93b0a4768)), by @y2w8
- Update nmrs to 3.5.13 & remove unused deps ([379e004](https://github.com/y2w8/nmrs-tui/commit/379e0042b376736da853a68ce831c1c556f302c6)), by @y2w8
- Add virtual Wi-Fi testbench script ([f077075](https://github.com/y2w8/nmrs-tui/commit/f077075ac80325bca076d9b058c87ea16fe88efc)), by @y2w8
- Compact logs ([5d8cfd2](https://github.com/y2w8/nmrs-tui/commit/5d8cfd2be10295c194af649e52574eaafb3654bd)), by @y2w8
- Consolidate workflows, add security audit, and speed up releases ([3557f4b](https://github.com/y2w8/nmrs-tui/commit/3557f4ba568ee29017c7584e8365ba9f8540424a)), by @y2w8
- Fmt ([8973c72](https://github.com/y2w8/nmrs-tui/commit/8973c7232c9d428351425efe5a5209a4cf63ea37)), by @y2w8
- Exclude dev files & guard portal open with http/https only ([7d59b3e](https://github.com/y2w8/nmrs-tui/commit/7d59b3e3337e23b10700f68ec5713723b29b2e43)), by @y2w8
- Known_networks sorts is active network then strength and alphabetical order ([64cee17](https://github.com/y2w8/nmrs-tui/commit/64cee17f8f4cada0cff9588ac957f864dbffa57b)), by @y2w8
- Update CHANGELOG.md for 0.2.0 ([3889449](https://github.com/y2w8/nmrs-tui/commit/3889449fa8e03babf51df24b807f452bdc1cd7fd)), by @y2w8

## [0.2.0] - 2026-12-18

### Added
- Password horizontal scrolling when its to long ([27f158d](https://github.com/y2w8/nmrs-tui/commit/27f158d9fd0267e460f9ffd743e890c83f121e79)), by @y2w8
- Status bar (#26) ([ec65b64](https://github.com/y2w8/nmrs-tui/commit/ec65b64a394bc9f165cade3b5b3ff6340cb3d62f)), by @y2w8
- Show per-device security and sort networks and devices ([5a08c36](https://github.com/y2w8/nmrs-tui/commit/5a08c36f973dda5e06964140877f38ef6b117e9a)), by @y2w8
- Add WPA-Enterprise popup and captive portal detection ([1053e76](https://github.com/y2w8/nmrs-tui/commit/1053e76b4a078c8e8a5a2755c72f047c2f67c344)), by @y2w8
- Show item number in tabs border ([6caefae](https://github.com/y2w8/nmrs-tui/commit/6caefaecb2c48102550ae0019fdb23247867ab68)), by @y2w8
- Git-cliff ([69b0b7c](https://github.com/y2w8/nmrs-tui/commit/69b0b7c49fa7f696807ace5e0ba443c0aadbe1fc)), by @y2w8


### Fixed
- Disconnect & connect for multiple devices ([5e287e2](https://github.com/y2w8/nmrs-tui/commit/5e287e22debc7dead5d833c89f5f6c82a7601eb6)), by @y2w8
- Config loading / merging ([9ed42e0](https://github.com/y2w8/nmrs-tui/commit/9ed42e07f43937d15b1fa156f88df55a446f5dcc)), by @y2w8
- Use with_context in logger & log_path fallback to cwd (real cwd) ([aa3852e](https://github.com/y2w8/nmrs-tui/commit/aa3852e9aec1e621c2f5f1e7110701e4c97c1abb)), by @y2w8
- Initialized logger at first ([4f49d24](https://github.com/y2w8/nmrs-tui/commit/4f49d245d087344fd6bc549ebcf495df93b0aae4)), by @y2w8
- Hide input value & include hidden in set() function ([b52bcf5](https://github.com/y2w8/nmrs-tui/commit/b52bcf5bacfafa908871aca3b78d921372f7f6ef)), by @y2w8
- Update Cargo deps and audit check ([193250b](https://github.com/y2w8/nmrs-tui/commit/193250b218c1af07e4942f0838bbaeff0cceada6)), by @y2w8
- Box<ConnectionError> and use fix subtracting panic ([a65d4db](https://github.com/y2w8/nmrs-tui/commit/a65d4db4c4f35f3aa2512f0cc3789abcaac26ed7)), by @y2w8
- Clamp x,y in anchor rect & print error when window is to small ([77345fc](https://github.com/y2w8/nmrs-tui/commit/77345fc3fa828be7a0a1f76d457261526b58b6ed)), by @y2w8
- Use network_events() instead of monitor_network_changes() to update networks ([a0b77a6](https://github.com/y2w8/nmrs-tui/commit/a0b77a65f0c97b5afaaf8f067f618448def500fa)), by @y2w8
- Clones per frame ([1a3f868](https://github.com/y2w8/nmrs-tui/commit/1a3f868dbe690031b286d2dc0259b414e3fe9d9e)), by @y2w8
- Return error when --config failed ([20030ac](https://github.com/y2w8/nmrs-tui/commit/20030ac08fdf3cda1f643a242f04ef52d4349ce3)), by @y2w8
- Sending SetStatus twice ([225f1b3](https://github.com/y2w8/nmrs-tui/commit/225f1b3ab448370a800ba4bba768e9203044aea0)), by @y2w8
- Cleaner code ([e1894c6](https://github.com/y2w8/nmrs-tui/commit/e1894c67bca5eb79f0fea82f8629b57c13cde3b2)), by @y2w8
- Code simplification ([a80e4ce](https://github.com/y2w8/nmrs-tui/commit/a80e4ce5cca77fce45de9cadce77601f07f96517)), by @y2w8


### Other
- Refactor UI Tabs, Popups, and Events ([d157a18](https://github.com/y2w8/nmrs-tui/commit/d157a18bd5fc6a86092c926fe4e32e16a7fef4aa)), by @y2w8
- Network changes monitor ([11f69b4](https://github.com/y2w8/nmrs-tui/commit/11f69b4d73a6ca74938edc40c49e04f93b0a4768)), by @y2w8
- Update nmrs to 3.5.13 & remove unused deps ([379e004](https://github.com/y2w8/nmrs-tui/commit/379e0042b376736da853a68ce831c1c556f302c6)), by @y2w8
- Add virtual Wi-Fi testbench script ([f077075](https://github.com/y2w8/nmrs-tui/commit/f077075ac80325bca076d9b058c87ea16fe88efc)), by @y2w8
- Compact logs ([5d8cfd2](https://github.com/y2w8/nmrs-tui/commit/5d8cfd2be10295c194af649e52574eaafb3654bd)), by @y2w8
- Consolidate workflows, add security audit, and speed up releases ([3557f4b](https://github.com/y2w8/nmrs-tui/commit/3557f4ba568ee29017c7584e8365ba9f8540424a)), by @y2w8
- Fmt ([8973c72](https://github.com/y2w8/nmrs-tui/commit/8973c7232c9d428351425efe5a5209a4cf63ea37)), by @y2w8
- Exclude dev files & guard portal open with http/https only ([7d59b3e](https://github.com/y2w8/nmrs-tui/commit/7d59b3e3337e23b10700f68ec5713723b29b2e43)), by @y2w8
- Known_networks sorts is active network then strength and alphabetical order ([64cee17](https://github.com/y2w8/nmrs-tui/commit/64cee17f8f4cada0cff9588ac957f864dbffa57b)), by @y2w8


## [0.1.1] - 2026-08-01
### Added
- Renovate bot ([#2](https://github.com/y2w8/nmrs-tui/pull/2))
- Configuration through `config.ron` ([#1](https://github.com/y2w8/nmrs-tui/pull/1))  
- Airplane mode ([9308944](https://github.com/y2w8/nmrs-tui/commit/930894481efe336d80f9c3b20bcd7690c2b31446))

### Fixed
- Stop scaning when password popup is open, this prevent selected network to change ([0f84928](https://github.com/y2w8/nmrs-tui/commit/0f8492841d4975162c86cfd91a85fe360704b6b9))

## [0.1.0] - 2026-06-19
First release!!
