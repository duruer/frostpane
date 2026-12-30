# Changelog

## [1.3.6](https://github.com/duruer/frostpane/compare/v1.3.5...v1.3.6) (2026-12-30)


### Bug Fixes

* show snow on KDE Plasma Wayland ([33557d4](https://github.com/duruer/frostpane/commit/33557d47c3f5c3965cc595646ae436108001cde6))
* stop crashing at exit on Wayland with NVIDIA ([c0658b8](https://github.com/duruer/frostpane/commit/c0658b81c14112b49d139b54f3b57a7225a98688))

## [1.3.5](https://github.com/duruer/frostpane/compare/v1.3.4...v1.3.5) (2026-12-29)


### Bug Fixes

* keep snow from slipping under the taskbar ([84e42c7](https://github.com/duruer/frostpane/commit/84e42c78de8d6fd02ab4204f94e25b5692d00d7d)), closes [#5](https://github.com/duruer/frostpane/issues/5)

## [1.3.4](https://github.com/duruer/frostpane/compare/v1.3.3...v1.3.4) (2026-12-27)


### Bug Fixes

* let snow settle on panels the X11 shell draws itself ([19bf836](https://github.com/duruer/frostpane/commit/19bf836edde126e2d34b6d369a67c6f92e03a7cf)), closes [#4](https://github.com/duruer/frostpane/issues/4)
* shed snow step by step when a window is dragged ([1731bec](https://github.com/duruer/frostpane/commit/1731becbc802c4760d98fd47e8cc79ff3058e948)), closes [#4](https://github.com/duruer/frostpane/issues/4)

## [1.3.3](https://github.com/duruer/frostpane/compare/v1.3.2...v1.3.3) (2026-12-23)


### Bug Fixes

* ask again when an update loses the macOS Accessibility grant ([b915ef8](https://github.com/duruer/frostpane/commit/b915ef80e7ea29142ae0c4fea5722a7610b35b61))
* bring the weather back after the GPU device was lost ([79dd0fc](https://github.com/duruer/frostpane/commit/79dd0fcefe4d121a48433ecdaca3da045ba48c7e))
* deliver by train exactly once when quitting ([22908f3](https://github.com/duruer/frostpane/commit/22908f3c73fb10f44c440239441c34cb6d03e226))
* deliver Linux system events to the app ([81785dc](https://github.com/duruer/frostpane/commit/81785dcce142b1c7b9ecf6191c57a2c20ee59176))
* do not restart after the update card was closed ([1e3a3ac](https://github.com/duruer/frostpane/commit/1e3a3acac5d3820584b8424f6b073caf12cd9602))
* draw the weather on a display wider than 8192 points ([f711c45](https://github.com/duruer/frostpane/commit/f711c45cd528c24b6be6ccf9188317256a81c39e))
* finish wallpaper packs whose drawing was interrupted ([cf4917c](https://github.com/duruer/frostpane/commit/cf4917cef24d0793423a6d16240d6293b7609fa4))
* follow winit's DPI rule on X11 ([33137b8](https://github.com/duruer/frostpane/commit/33137b8c2ffb42ad5f40cea08b21e527f31f2e3f))
* forget the old city's weather when the city is cleared ([8557f3d](https://github.com/duruer/frostpane/commit/8557f3d7198c0a3706597e2a35bf09a13c13bf47))
* hold the automatic install after the update card was closed ([f535008](https://github.com/duruer/frostpane/commit/f535008f9645ae088757b084616ccd199cbe53fa))
* ignore the Dock's clear full-screen window on macOS ([b4b5127](https://github.com/duruer/frostpane/commit/b4b512700b5273a41a0e521181618aca1177ff48))
* keep a copy of an unreadable settings file ([9c1b24c](https://github.com/duruer/frostpane/commit/9c1b24cc4d6cb595b5ea1d1d584064160f2a759b))
* keep behind-windows weather above the wallpaper on a split desktop ([0313c88](https://github.com/duruer/frostpane/commit/0313c88b0231d54ca547a31fb7a2d6e37d818484))
* keep launch at login working after the app folder was moved ([3c2ca18](https://github.com/duruer/frostpane/commit/3c2ca186aa06ed7b8434bf9d2d25b0b20507a37e))
* keep objects pulled to the bottom edge on their monitor ([cf79359](https://github.com/duruer/frostpane/commit/cf7935951fea9996ef0855ab7b6ac5517bd40253))
* keep the tree card's buttons inside the card ([1bcb62e](https://github.com/duruer/frostpane/commit/1bcb62e8cf49e6493ef94c03e21845fd259675df))
* keep the weather settings when an overlay rebuild fails, and retry it ([409e03e](https://github.com/duruer/frostpane/commit/409e03e0df34f0b42a7c371d5221f1eebac7bf25))
* land balls and trees only on a floor they were above ([4a4c8c8](https://github.com/duruer/frostpane/commit/4a4c8c84b416b8021295e88b2a5fed83cc917df9))
* leave the login entry alone while its drive is away ([2825815](https://github.com/duruer/frostpane/commit/28258157368a72bd99849af4065d0b8069d07412))
* let the gift box land on the floor of its own monitor ([4fd6e80](https://github.com/duruer/frostpane/commit/4fd6e80a6ae8f32c2796748e76803735d9b11893))
* let the yeti chase the train again ([7845bf6](https://github.com/duruer/frostpane/commit/7845bf630d8687f122e5b534ff8075ab95e5a8c4))
* list every release under What's new ([7027041](https://github.com/duruer/frostpane/commit/70270412a770ec96229eca3c9230a647e466dd1d))
* make the decoration picker large enough for its content ([2fa6e1a](https://github.com/duruer/frostpane/commit/2fa6e1a8f616e36759a61a2c1b2ad5222b3a57c8))
* notice when the taskbar changes the work area ([68f812f](https://github.com/duruer/frostpane/commit/68f812f659a97f950c5f604d74a84383c09e65b4))
* put macOS desktop windows above Finder's icons ([4ab150a](https://github.com/duruer/frostpane/commit/4ab150a06407766579d132281601ada9c1112d23))
* quit without waiting for a request in flight ([b2768fb](https://github.com/duruer/frostpane/commit/b2768fbeae964ba11a23ced6f496d1cd5372785e))
* remove the previous exe soon after an update ([07820b3](https://github.com/duruer/frostpane/commit/07820b3403e0bab6628b20bba3a5b94a91cbdae1))
* save settings even when the first backup name is blocked ([5915aae](https://github.com/duruer/frostpane/commit/5915aae633fdf28175b837b530e043fb7217ae9c))
* show the window when the running macOS app is opened again ([8a5c1c7](https://github.com/duruer/frostpane/commit/8a5c1c751266c200245a66339d0d0b51f1b22830))
* stop darkening day and night thumbnails twice ([56fd809](https://github.com/duruer/frostpane/commit/56fd809698a472267f5ae42e43956c84cd709d5e))

## [1.3.2](https://github.com/duruer/frostpane/compare/v1.3.1...v1.3.2) (2026-12-23)


### Bug Fixes

* hold objects back at monitor corners too ([2390f44](https://github.com/duruer/frostpane/commit/2390f4485c6e2183fa4a650d36aa9fc95b04be0f))
* keep monitor positions that never overlapped ([e29c365](https://github.com/duruer/frostpane/commit/e29c365720e1e3c081733bba6e4ec04346037260))
* keep monitors with different scales apart in global points ([f77496a](https://github.com/duruer/frostpane/commit/f77496a01cce4c03694e985de724908320a94fe4))
* retry a failed forecast within minutes instead of 3 hours ([247f232](https://github.com/duruer/frostpane/commit/247f2320a56500019b0f75041d1038afdfd35b92))
* wait before retrying a failed automatic update ([f20c1c3](https://github.com/duruer/frostpane/commit/f20c1c37fe9221833bea7e2f99ed9bd0f1064ec1))
* **wayland:** redraw the overlay on sway 1.9 and wlroots 0.17 ([5fbd25b](https://github.com/duruer/frostpane/commit/5fbd25b30e32a39951f5203f6c0606adc2e2c01d))

## [1.3.1](https://github.com/duruer/frostpane/compare/v1.3.0...v1.3.1) (2026-12-22)


### Bug Fixes

* keep snowmen while the weather is unknown and when a screen goes away ([e6e0039](https://github.com/duruer/frostpane/commit/e6e0039c4b757652c2356c3e394eb47e1d91adff))
* **windows:** start on 32-bit Windows and without the VC++ runtime ([af6afc8](https://github.com/duruer/frostpane/commit/af6afc884a08cefa9464915e621a8885c41f66ef)), closes [#11071](https://github.com/duruer/frostpane/issues/11071)

# [1.3.0](https://github.com/duruer/frostpane/compare/v1.2.0...v1.3.0) (2026-12-04)


### Bug Fixes

* rebuild unchanged displays on Windows and X11 ([5c722fd](https://github.com/duruer/frostpane/commit/5c722fdfeb22fb77b29bb868944ca510350fe211))


### Features

* **macos:** snow on desktop widgets and the real Dock shape ([92d6787](https://github.com/duruer/frostpane/commit/92d6787fba50dd09ecaee99ba94086e1a5ac3857))

# [1.2.0](https://github.com/duruer/frostpane/compare/v1.1.4...v1.2.0) (2026-11-18)


### Bug Fixes

* **macos:** no idle wake-ups from the loop wrapper, menu bar agent policy ([27db0b1](https://github.com/duruer/frostpane/commit/27db0b16b8cc67364af29ddfbdbef5f24758d35a))
* overlay and sprite hooks for scaled X11 and Wayland sessions ([6e84f3d](https://github.com/duruer/frostpane/commit/6e84f3d75987f244a361ce9d11e71fc1ffea797a))
* softer crystal arms on near snowflakes ([85681bf](https://github.com/duruer/frostpane/commit/85681bf008d17376ab86e3bf76b73a58be426526))
* transparent card windows on macOS and Linux ([6edcc20](https://github.com/duruer/frostpane/commit/6edcc205b6555bce32ff5ebef13bf6c8a3c156ea))
* transparent card windows on Windows ([38b022b](https://github.com/duruer/frostpane/commit/38b022b1cee8c92d4fa94b9d66d24869c67e2e52))


### Features

* Frostpane app icon ([5fce59f](https://github.com/duruer/frostpane/commit/5fce59f37e65f0f3d7fd9f4a23bb431851112040))
* install updates from inside the app ([a3819b3](https://github.com/duruer/frostpane/commit/a3819b312417ddedcac94b50b5d6ebb1228697ea))
* **linux:** add platform-free X11 backend logic ([3e6d5ba](https://github.com/duruer/frostpane/commit/3e6d5ba791d31f5ee4eda69c651a05cce6597a26))
* **linux:** implement the X11 backend ([1a40b49](https://github.com/duruer/frostpane/commit/1a40b497f50039f20199d8b03ff87e77f9a6a499))
* **linux:** pure logic for session services ([7d01e85](https://github.com/duruer/frostpane/commit/7d01e85e711bc74939db7fbedbbfebba0e3704f1))
* **linux:** single instance, D-Bus system events, autostart, wallpaper ([8f7f3d8](https://github.com/duruer/frostpane/commit/8f7f3d8c796403e4bc05c1544336ee104663d10b))
* macOS and Linux support ([e33965c](https://github.com/duruer/frostpane/commit/e33965c5f3d6150ff3df5c3ec8e59b21a4c1977b))
* **macos:** implement the macOS backend ([c0c1ba5](https://github.com/duruer/frostpane/commit/c0c1ba5b12115aa2cbda6895b442dbb9584d268c))
* snowflakes with real shapes and a gentle tumble ([78f3c0a](https://github.com/duruer/frostpane/commit/78f3c0a9fe841837331033a176b4ca4b505832f4))
* **wayland:** add platform-free Wayland logic and KWin script ([d13c837](https://github.com/duruer/frostpane/commit/d13c837ba3965acaa6fbb0b2d69a2a51d1c2fa60))
* **wayland:** layer-shell overlay, sprite surfaces and window sources ([8b20185](https://github.com/duruer/frostpane/commit/8b201859741914125eaacd45c56121b5640ede2f))

## [1.1.4](https://github.com/duruer/frostpane/compare/v1.1.3...v1.1.4) (2026-11-18)


### Bug Fixes

* keep the window size when dragging it between monitors ([db78768](https://github.com/duruer/frostpane/commit/db787687e61f86b0481acf909bb68e5ffc153ffd))

## [1.1.3](https://github.com/duruer/frostpane/compare/v1.1.2...v1.1.3) (2026-11-18)


### Bug Fixes

* **release:** read workspace member names from CRLF manifests ([89d9ccb](https://github.com/duruer/frostpane/commit/89d9ccb4b59d7bc45b6bc870be215f9d24874ea2))
* **release:** repair the member-name match in the version bump script ([5326803](https://github.com/duruer/frostpane/commit/53268035cad8871d1992cea0aedf4f16d74e809f))

## [1.1.2](https://github.com/duruer/frostpane/compare/v1.1.1...v1.1.2) (2026-11-18)


### Bug Fixes

* **release:** bump only workspace crates in Cargo.lock ([2c0943f](https://github.com/duruer/frostpane/commit/2c0943f157752495ad9b233a15941f8f04bbf5f5))

## [1.1.1](https://github.com/duruer/frostpane/compare/v1.1.0...v1.1.1) (2026-11-18)


### Bug Fixes

* build a weather's pipelines before the render thread needs them ([a9b532c](https://github.com/duruer/frostpane/commit/a9b532c82187b1a0bd6de8fc9fcadc19d8b1927a))
* stop the update notice from crashing a hidden app ([74bd24b](https://github.com/duruer/frostpane/commit/74bd24b6d73a927a21b60b630dd9886077e671d5))


### Performance Improvements

* cut GPU device memory from ~800 MB to ~220 MB ([a82bbfb](https://github.com/duruer/frostpane/commit/a82bbfb42855f7bc689fba55c11401baf7acb7ff))
* log overlay frame pacing under FROSTPANE_LOG=debug ([657d98b](https://github.com/duruer/frostpane/commit/657d98b8bab90041fa40631b0e03e2d6f7a528ea))
* memory-map the bold UI font files ([4602a13](https://github.com/duruer/frostpane/commit/4602a132969e3413521a442952d3efa681a3b914))
* slow egui passes to 1 Hz while nothing of egui shows ([0c0d722](https://github.com/duruer/frostpane/commit/0c0d7229bda962257ac51fc6da80f5e2a0ee0c68))
* two overlay swap chain buffers, as the spec has ([557ac0e](https://github.com/duruer/frostpane/commit/557ac0e3e96bed3e93133cb43ac0d99ebd87a66b))
* upload each overlay frame once through a staging belt ([4a8af89](https://github.com/duruer/frostpane/commit/4a8af89c325fe757b208eb5687c8646847c50ead))

# [1.1.0](https://github.com/duruer/frostpane/compare/v1.0.0...v1.1.0) (2026-11-18)


### Features

* add Turkish and Kazakh translations ([eb5c7aa](https://github.com/duruer/frostpane/commit/eb5c7aa180b0326b62b3726ccbb7ceac43940b30))

# 1.0.0 (2026-11-18)


### Bug Fixes

* build on 32-bit Windows ([aa0d114](https://github.com/duruer/frostpane/commit/aa0d114e6da36f1ed55d5a740852bec86c54a63a))


### Features

* initial Frostpane release ([c8570be](https://github.com/duruer/frostpane/commit/c8570beda0d01ffb185644366dbeefd7d8a27181))
