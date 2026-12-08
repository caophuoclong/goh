# Changelog

## [2.9.0](https://github.com/caophuoclong/goh/compare/v2.8.0...v2.9.0) (2026-12-08)


### Features

* **popup:** draw the popup in Windows Terminal for zsh in WSL ([550a362](https://github.com/caophuoclong/goh/commit/550a3621d9f3c59f1572ae943b4e33075ac7fa24))
* **popup:** draw the popup in Windows Terminal for zsh in WSL ([8a35179](https://github.com/caophuoclong/goh/commit/8a351796f73037ee5d79291feb27ed6dde49051b))
* **windows:** run goh natively on Windows with PowerShell menus as you type ([36c2cf8](https://github.com/caophuoclong/goh/commit/36c2cf86fef4f86bf0410cfa2bac058f701fb005))


### Bug fixes

* **ci:** compile the Linux tests, update serde_json and pin the stable toolchain action ([aa9e9bf](https://github.com/caophuoclong/goh/commit/aa9e9bf72a2950ed035fd3538f4038d8c72268fe))
* **install:** spell the package check as an if, for shellcheck SC2015 ([51755b3](https://github.com/caophuoclong/goh/commit/51755b322e1f643d2b3dedaee01bb36bd7915c9c))

## [2.8.0](https://github.com/caophuoclong/goh/compare/v2.7.2...v2.8.0) (2026-12-06)


### Features

* **cd:** match folders you visit often the way zoxide does ([b9d87e5](https://github.com/caophuoclong/goh/commit/b9d87e5e2bae1d0df702ed7be7ee7b25ceaa150d))
* **cd:** match folders you visit often the way zoxide does ([eab7a9d](https://github.com/caophuoclong/goh/commit/eab7a9d818296237eedd5eadb1202eda48587b89))

## [2.7.2](https://github.com/caophuoclong/goh/compare/v2.7.1...v2.7.2) (2026-12-06)


### Bug fixes

* **popup:** follow a dragged window from the window server's position ([90f136d](https://github.com/caophuoclong/goh/commit/90f136dc73b12c1b918db0773f8575b254f9d006))
* **popup:** follow a dragged window from the window server's position ([6c9897b](https://github.com/caophuoclong/goh/commit/6c9897be573c50930c10c677c2011643cd02007f))

## [2.7.1](https://github.com/caophuoclong/goh/compare/v2.7.0...v2.7.1) (2026-12-06)


### Bug fixes

* **popup:** keep up with a dragged terminal window ([451da8d](https://github.com/caophuoclong/goh/commit/451da8d2662ad4dafc36ed0893b16f34305ec082))
* **deps:** bump url to 2.5.9 ([8976b69](https://github.com/caophuoclong/goh/commit/8976b692b9e5693e38579524290dd03e8b84cb95))
* **deps:** bump url to 2.5.9 ([a1f8aed](https://github.com/caophuoclong/goh/commit/a1f8aede3bbf382d42bc384ddc22843550d54a10))

## [2.7.0](https://github.com/caophuoclong/goh/compare/v2.6.4...v2.7.0) (2026-11-11)


### Features

* **git:** list the previously checked-out branch first ([f3efad5](https://github.com/caophuoclong/goh/commit/f3efad5230bd50a55006618fdb1e8051924236a4))
* **git:** list the previously checked-out branch first ([f8d1309](https://github.com/caophuoclong/goh/commit/f8d1309687dd127f4f1322aae15f523a2a81162b)), closes [#67](https://github.com/caophuoclong/goh/issues/67)
* **zsh:** open the history as a menu with Up at an empty prompt ([3428bfd](https://github.com/caophuoclong/goh/commit/3428bfd51d778e7734287ee7f97c1d43d8d2c0ed))
* **zsh:** open the history as a menu with Up at an empty prompt ([0b467cf](https://github.com/caophuoclong/goh/commit/0b467cfe62a0fd37c0b1550551295af8b084266f)), closes [#68](https://github.com/caophuoclong/goh/issues/68)

## [2.6.4](https://github.com/caophuoclong/goh/compare/v2.6.3...v2.6.4) (2026-11-08)


### Bug fixes

* **zsh:** open the live menu when the daemon or a slow program answers late ([3c6c1a5](https://github.com/caophuoclong/goh/commit/3c6c1a57f12bfde5cf3b110fabb7f5aa31071ae8))
* **zsh:** open the live menu when the daemon or a slow program answers late ([864de42](https://github.com/caophuoclong/goh/commit/864de4233f73c4bf1a5b09e711313926100dbdba))

## [2.6.3](https://github.com/caophuoclong/goh/compare/v2.6.2...v2.6.3) (2026-11-05)


### Bug fixes

* **popup:** draw the folder tree as joined lines and keep foreign folders out of it ([1e6b18c](https://github.com/caophuoclong/goh/commit/1e6b18ca1c436f7da8d9cb060e4710def981f766))
* **popup:** draw the folder tree as joined lines and keep foreign folders out of it ([f6b6691](https://github.com/caophuoclong/goh/commit/f6b66912202b43efbb66366919c898168e036392))

## [2.6.2](https://github.com/caophuoclong/goh/compare/v2.6.1...v2.6.2) (2026-11-05)


### Bug fixes

* **zsh:** anchor the box under the word with prompts that run a command ([a9424f0](https://github.com/caophuoclong/goh/commit/a9424f06d3a7b342828ba6b0498056e3d1a7d8a6))
* **zsh:** anchor the box under the word with prompts that run a command ([0c16ea2](https://github.com/caophuoclong/goh/commit/0c16ea2271f9c6b08ed12b8ff9a933630cc97ab4)), closes [#58](https://github.com/caophuoclong/goh/issues/58)

## [2.6.1](https://github.com/caophuoclong/goh/compare/v2.6.0...v2.6.1) (2026-11-04)


### Bug fixes

* **release:** bring Cargo.lock up to 2.6.0 ([bec35a4](https://github.com/caophuoclong/goh/commit/bec35a43c5d396235386ec4e229667d95e865d57))
* **release:** bring Cargo.lock up to 2.6.0 ([d2625f5](https://github.com/caophuoclong/goh/commit/d2625f5b13261eab95f46323b44ed1371a225157))

## [2.6.0](https://github.com/caophuoclong/goh/compare/v2.5.0...v2.6.0) (2026-11-04)


### Features

* **zsh:** open folders as a tree with → and ← ([82482ea](https://github.com/caophuoclong/goh/commit/82482ea120f7a312e6f71ecefeefc32f7073a133))
* **zsh:** open folders as a tree with → and ← ([66f5d4c](https://github.com/caophuoclong/goh/commit/66f5d4cca49d1025a3d56cc8e24bc6b79d927bc0))

## [2.5.0](https://github.com/caophuoclong/goh/compare/v2.4.1...v2.5.0) (2026-11-02)


### Features

* enhance file icon support and update Nerd Fonts version ([ccfab10](https://github.com/caophuoclong/goh/commit/ccfab10a472aa9b627930776241dea9684f8cd2f))

## [2.4.1](https://github.com/caophuoclong/goh/compare/v2.4.0...v2.4.1) (2026-11-01)


### Bug fixes

* **popup:** hide the popup while the terminal is scrolled back ([7c6e883](https://github.com/caophuoclong/goh/commit/7c6e8836c7c6b22726be3177be341cb20258c6a2))

## [2.4.0](https://github.com/caophuoclong/goh/compare/v2.3.0...v2.4.0) (2026-11-01)


### Features

* **popup:** draw the inline menu's Nerd Font icons with a bundled font ([db18083](https://github.com/caophuoclong/goh/commit/db18083a46a8985982ca3d18a089d0b6f31b2817))


### Bug fixes

* **popup:** read iTerm2's profile font when its preferences hold dates ([3aaae4c](https://github.com/caophuoclong/goh/commit/3aaae4c61aa1a7469e319ce374364ecfb5b6ae60))

## [2.3.0](https://github.com/caophuoclong/goh/compare/v2.2.0...v2.3.0) (2026-11-01)


### Features

* **audit:** add detailed audit report for inline box rendering and command icons ([c46303b](https://github.com/caophuoclong/goh/commit/c46303ba0c2124ce7e193a23fffbd069668aba83))
* **zsh:** title, description column and Nerd Font icons in the inline box ([e28817f](https://github.com/caophuoclong/goh/commit/e28817fc091c4f42267d5e5bb7474f7a3a0ff5f6))
* **zsh:** title, description column and Nerd Font icons in the inline box ([5ff2841](https://github.com/caophuoclong/goh/commit/5ff284139a2ef01c877a1e4136622a71ebfc157d))


### Bug fixes

* **zsh:** run ssh through goh ssh with display.mode inline ([42d7209](https://github.com/caophuoclong/goh/commit/42d7209e755e0d05f716881a6efb6561d0e97532))

## [2.2.0](https://github.com/caophuoclong/goh/compare/v2.1.1...v2.2.0) (2026-10-31)


### Features

* **bash:** a menu with descriptions as you type under ble.sh ([f65a0b0](https://github.com/caophuoclong/goh/commit/f65a0b0160d3c8edf4d50aa4622f7a05cd7b2ca6))
* **cli:** goh menu --late marks a menu still waiting for a program ([f0f9731](https://github.com/caophuoclong/goh/commit/f0f97316a4bd0c748f3fb1c1c553fb8d258a75cb))
* **config:** add display.inlineStyle (box or flat) ([56c2eef](https://github.com/caophuoclong/goh/commit/56c2eef8bff7f07f99952b70635c1289dbc265ee))
* **daemon:** providers for docker networks and volumes, tmux, systemd units and processes ([51bcccc](https://github.com/caophuoclong/goh/commit/51bcccc2fa30b901335146f01cacbbfdd8e6f79d))
* **daemon:** tell the client when a program's answer is still coming ([85df4a9](https://github.com/caophuoclong/goh/commit/85df4a90d2715455551b0b6d2e8efb46a8e5d185))
* expand completion sources and shell menus ([975c63b](https://github.com/caophuoclong/goh/commit/975c63be1cc3c4f5f2ea2b8c7aa0d3dd902e9cd4))
* **goh:** implement quality gates for daemon behavior, performance, and binary size ([dffcd1e](https://github.com/caophuoclong/goh/commit/dffcd1e08509542876818974a4658f8f23d53c7b))
* **nu:** a bordered menu of goh's candidates as you type ([dbacdbd](https://github.com/caophuoclong/goh/commit/dbacdbdaa4f5c079cb312d4ae4fe88967b429e1c))
* **pwsh:** suggestions as you type in PSReadLine's list ([d87f5a3](https://github.com/caophuoclong/goh/commit/d87f5a38ccc80aff3df54dfb0bbf83609b0742eb))
* **spec:** bundle about 85 more commands ([2fbbd87](https://github.com/caophuoclong/goh/commit/2fbbd8714398e78e9e5bd146f38e606e343fc235))
* **spec:** suggest networks, volumes, tmux targets, units and processes ([31842ae](https://github.com/caophuoclong/goh/commit/31842ae2dc21bbd0abeb408341157e1931762467))
* **zsh:** draw the inline menu as a box under the word ([7b734d7](https://github.com/caophuoclong/goh/commit/7b734d746f095fbbfbae201044e7d58fc6a3637e))
* **zsh:** show a slow program's values when they arrive ([89703ec](https://github.com/caophuoclong/goh/commit/89703ec0edc3be5d2605fe18b3c88c365c079075))


### Bug fixes

* **bash:** yield to ble.sh in the user's locale ([eadd1a5](https://github.com/caophuoclong/goh/commit/eadd1a519e20a7239b37f80f5435a7b1038c531f))
* **build:** fail the size check when a binary is missing ([11de7c0](https://github.com/caophuoclong/goh/commit/11de7c033e31254733d5a047b93aca9bb86a2bde))
* **daemon:** exit when the socket is removed or replaced ([37f65f9](https://github.com/caophuoclong/goh/commit/37f65f94a7f81786c81fbd28468b1ba3ceed10ac))
* **daemon:** keep Linux kernel thread names whole ([7394e7e](https://github.com/caophuoclong/goh/commit/7394e7e645d86078411fd93347b409e7574c8e82))
* **daemon:** stricter systemd and tmux provider parsing ([fec1ac8](https://github.com/caophuoclong/goh/commit/fec1ac88954a65def016f07d5dea893be4742bc7))
* **nushell:** fail open when goh is missing or answers badly ([ebac6bf](https://github.com/caophuoclong/goh/commit/ebac6bf8f05630a7e1f62928a3414a5f250891be))
* **nu:** use valid session IDs for small process IDs ([c8d2c68](https://github.com/caophuoclong/goh/commit/c8d2c68c5100b62c2985d4d85ed2922975063fb3))
* **powershell:** check the predictor's suggestions like the goh client does ([b2ccb5b](https://github.com/caophuoclong/goh/commit/b2ccb5bdf6cf34cb9b4ffd495ff38fa71521026c))
* **pwsh:** honour display.live from the config file ([0a38bcb](https://github.com/caophuoclong/goh/commit/0a38bcbad9317e04e6a9c3c7b12977f41de9fe84))
* **pwsh:** keep the predictor alive after Tab and fail open ([8d7c5a8](https://github.com/caophuoclong/goh/commit/8d7c5a8ddd8a4cf9cef2d6741fe70914e6f5030f))
* **zsh:** anchor the box at the word and test its highlights ([fe2d99a](https://github.com/caophuoclong/goh/commit/fe2d99a50fbadb237750c3a9903bda094a5405fa))
* **zsh:** clear the menu after Ctrl-C and close it at once beside bindkey -s keys ([b04d061](https://github.com/caophuoclong/goh/commit/b04d06121c0f6d13c840ec72cf7bb77cdb6ce8f8))
* **zsh:** keep the box's background under the selected row's styles ([1ba9aa3](https://github.com/caophuoclong/goh/commit/1ba9aa34fb988dc2e24db09e5544d5d2046084db))
* **zsh:** late values respect Esc and the user's selection ([96280c9](https://github.com/caophuoclong/goh/commit/96280c98973256fe2676022ea7aba94fe05d0a9f))
* **zsh:** let Ctrl-C abort the line while a late answer is pending ([925b011](https://github.com/caophuoclong/goh/commit/925b0118128575b4b343300b1b2f169c62d148e0))
* **zsh:** place the box correctly under prompt_subst prompts ([5569155](https://github.com/caophuoclong/goh/commit/5569155d3e514004eb84a14afae80c42a6a07641))
* **zsh:** reset the late-answer retry count at each new line ([7b0fa35](https://github.com/caophuoclong/goh/commit/7b0fa357742f8102ffda345a637a1d543a1fbe69))

## [2.1.1](https://github.com/caophuoclong/goh/compare/v2.1.0...v2.1.1) (2026-10-31)


### Bug fixes

* **daemon:** list slow Docker containers and read the shell's own HISTFILE ([fe665f4](https://github.com/caophuoclong/goh/commit/fe665f464988315c914af207e771fc387014a6bd))
* **daemon:** list slow Docker containers and read the shell's own HISTFILE ([173725d](https://github.com/caophuoclong/goh/commit/173725dbc60ea1e9a6916b562dbcc295d5322cfe))

## [2.1.0](https://github.com/caophuoclong/goh/compare/v2.0.0...v2.1.0) (2026-10-31)


### Features

* **history:** offer zsh history lines with their secrets masked ([bef8b64](https://github.com/caophuoclong/goh/commit/bef8b64faf4a1343b3f48aae6aea1474fab43e2e))
* **zsh:** close the menu on Esc at once and offer history secrets masked ([a8fab80](https://github.com/caophuoclong/goh/commit/a8fab8049bcd6ddc0be8a1b5e302e60403d36407))


### Bug fixes

* **zsh:** close the menu on Esc at once ([b1b63d6](https://github.com/caophuoclong/goh/commit/b1b63d65063436ffdbba84506a8903aeee59dfb7))

## [2.0.0](https://github.com/caophuoclong/goh/compare/v1.11.0...v2.0.0) (2026-10-31)


### ⚠ BREAKING CHANGES

* **zsh:** Enter on a suggestion you moved to, or on a lone one, now runs the line instead of only inserting the suggestion. Set display.enterRuns to false in `goh config` to keep the old behaviour.

### Features

* **popup:** give Goh.app its icon ([432c533](https://github.com/caophuoclong/goh/commit/432c533b07aeb9f3c578b453b990a7a4fc548cce))
* **popup:** name the macOS app Goh, with a slot for its icon ([7241a6a](https://github.com/caophuoclong/goh/commit/7241a6a4b0e524504f8644bd794a5d17d372fad3))
* **zsh:** Enter takes the picked suggestion and runs the line ([49c6194](https://github.com/caophuoclong/goh/commit/49c6194c9170869bd9ca477702aad162dd3c3837))


### Bug fixes

* **popup:** check the permission again before asking for it ([190e208](https://github.com/caophuoclong/goh/commit/190e208cbb7baa5a7067c1638e0670e588a42a8a))

## [1.11.0](https://github.com/caophuoclong/goh/compare/v1.10.2...v1.11.0) (2026-10-31)


### Features

* draw the popup over ssh with `goh ssh` ([6bd2c10](https://github.com/caophuoclong/goh/commit/6bd2c107cea0d6cb0c731819c9b48cb5ceb3429c))
* **risk:** warn about database, data-deleting and publishing commands, in red ([e443c94](https://github.com/caophuoclong/goh/commit/e443c94d7659514c0fe94ebda1bea754c58eabfc))
* **ssh:** offer a session-only copy, ask in a highlighted question ([0dfeac0](https://github.com/caophuoclong/goh/commit/0dfeac04750d646872ea7590c3eb5899cd9eee44))
* **ssh:** wrap ssh and offer goh to hosts that have none ([c6d0ea4](https://github.com/caophuoclong/goh/commit/c6d0ea47341b14bed66be99f15d2a8b2f3431ab5))

## [1.10.2](https://github.com/caophuoclong/goh/compare/v1.10.1...v1.10.2) (2026-10-30)


### Bug fixes

* **popup:** keep goh-popup's macOS permission across updates ([c1e8504](https://github.com/caophuoclong/goh/commit/c1e85045fe4c4972a62e02ba670aa5eeee2f644a))

## [1.10.1](https://github.com/caophuoclong/goh/compare/v1.10.0...v1.10.1) (2026-10-30)


### Bug fixes

* **core:** rank directories by their last component ([0081951](https://github.com/caophuoclong/goh/commit/008195155686a19fd78f47f3190c2a5b9f2fd097))

## [1.10.0](https://github.com/caophuoclong/goh/compare/v1.9.0...v1.10.0) (2026-10-30)


### Features

* **zsh:** Enter accepts a lone suggestion; document Linux install ([7bb7422](https://github.com/caophuoclong/goh/commit/7bb7422c20d602d24344b5e4ce33a08fc216e52c))

## [1.9.0](https://github.com/caophuoclong/goh/compare/v1.8.0...v1.9.0) (2026-10-30)


### Features

* enhance command prediction and history suggestions in zsh adapt… ([4e02064](https://github.com/caophuoclong/goh/commit/4e0206422db50f64e7ad36d4c81384cd6c72703d))
* enhance command prediction and history suggestions in zsh adapter and config ([c74a052](https://github.com/caophuoclong/goh/commit/c74a05218579b9ae32778b85b19b0eeabc04ac92))

## [1.8.0](https://github.com/caophuoclong/goh/compare/v1.7.1...v1.8.0) (2026-10-30)


### Features

* **anchor:** add capability-driven Linux X11 and AT-SPI caret provider ([fe86e04](https://github.com/caophuoclong/goh/commit/fe86e04f5ff00b242772867eb7ae8f3b271a628a))
* **popup:** add focus-preserving X11 surfaces and Linux font lookup ([b8422fa](https://github.com/caophuoclong/goh/commit/b8422faeff6211eaa3548e8482b0e12a35cb3f0c))


### Bug fixes

* **anchor:** reject ambiguous Linux terminal panes and cover fallback ([430ea94](https://github.com/caophuoclong/goh/commit/430ea944e40eb439ccccfcb9b2137e89971ff116))
* **install:** include popup in Linux source installations ([6e035a0](https://github.com/caophuoclong/goh/commit/6e035a00bcf64a4163557ad8cd174926c3d1aec7))


### Performance

* **anchor:** reuse Linux X11 and AT-SPI connections across caret checks ([f021ad8](https://github.com/caophuoclong/goh/commit/f021ad8b5766774e1b1dc40e3bcbcdd5fa6bc50f))

## [1.7.1](https://github.com/caophuoclong/goh/compare/v1.7.0...v1.7.1) (2026-10-29)


### Bug fixes

* **anchor:** switch on VS Code's accessibility tree ([6b345ae](https://github.com/caophuoclong/goh/commit/6b345aef15b90e68a47158a05b056cfc012c25cd))
* **anchor:** switch on VS Code's accessibility tree ([4df972d](https://github.com/caophuoclong/goh/commit/4df972d76f198e4b35aacfb6219617baaf2f9945))

## [1.7.0](https://github.com/caophuoclong/goh/compare/v1.6.0...v1.7.0) (2026-10-29)


### Features

* completion features users asked Fig for (wrappers, git aliases, kubectl, project scripts, 18 specs) ([1f97ace](https://github.com/caophuoclong/goh/commit/1f97ace8b25b754287ff93d2fc499424fed9b933))

## [1.6.0](https://github.com/caophuoclong/goh/compare/v1.5.0...v1.6.0) (2026-10-29)


### Features

* **config:** popup.ownPermission turns on goh-popup's own permission ([3ea080e](https://github.com/caophuoclong/goh/commit/3ea080e68971e93ac6aaaa34d10252905bb4bbeb))
* history ghost text from the zsh history, smarter history lines, and goh-popup's own permission ([a378b9a](https://github.com/caophuoclong/goh/commit/a378b9adab113bd7aa602036edd3bd879de02732))
* **history:** do not offer again a line that did its job once ([e4b7399](https://github.com/caophuoclong/goh/commit/e4b73991b4f717293029cfeaef2ac5f27279943a))
* **history:** read the zsh history and show its best line as ghost text ([df56c3c](https://github.com/caophuoclong/goh/commit/df56c3c56314fdc5cd540b0adaf82a51171cd988))
* **popup:** opt-in Accessibility permission for goh-popup itself ([32db3f6](https://github.com/caophuoclong/goh/commit/32db3f6e327c75feb79e23d4fe402c7fc929279f))


### Bug fixes

* **zsh:** run other plugins' widgets without goh's no_unset ([d719461](https://github.com/caophuoclong/goh/commit/d71946138b89c6e4def775495ed21930f6ab14f0))

## [1.5.0](https://github.com/caophuoclong/goh/compare/v1.4.1...v1.5.0) (2026-10-29)


### Features

* opt-in notice when a newer goh release exists ([bf87f90](https://github.com/caophuoclong/goh/commit/bf87f90e18faba894c90dd22d9dec5207e8a06c9))


### Bug fixes

* **daemon:** wait for a just-started daemon to answer before the first request ([1025b9f](https://github.com/caophuoclong/goh/commit/1025b9f44502468d3231fe79c6cd1026ffbef354))
* wait for a cold-started daemon to answer, and harden the workflows for zizmor ([fa91e10](https://github.com/caophuoclong/goh/commit/fa91e10fcfea0fb4ddbb7e8298ebec0e1d1649b7))
* **zsh:** hide the popup on Ctrl+C even when a plugin replaces zle-line-init ([033875f](https://github.com/caophuoclong/goh/commit/033875f542001abbd2e64e4bfc4f0c6b17227fd8))
* **zsh:** hide the popup on Ctrl+C even when a plugin replaces zle-line-init ([710f7f4](https://github.com/caophuoclong/goh/commit/710f7f4ea16e074935a04038f0c7ffd2604fb57a))

## [1.4.1](https://github.com/caophuoclong/goh/compare/v1.4.0...v1.4.1) (2026-10-28)


### Bug fixes

* **zsh:** keep the inline menu visible with zsh-autosuggestions, and reload the adapter on goh reload ([3e85a3a](https://github.com/caophuoclong/goh/commit/3e85a3af7a2e52f715e7daa4f2410856ee658719))
* **zsh:** keep the inline menu visible with zsh-autosuggestions, and reload the adapter on goh reload ([bf54234](https://github.com/caophuoclong/goh/commit/bf542342ed62abcbe7ff0d8f96b2c7e4959043a5))

## [1.4.0](https://github.com/caophuoclong/goh/compare/v1.3.0...v1.4.0) (2026-10-28)


### Features

* **zsh:** rework the inline menu with kind glyphs, warnings on every row and a detail line ([a701e4a](https://github.com/caophuoclong/goh/commit/a701e4a35a9f852a5b5f24d775cbebf25bdb1d68))

## [1.3.0](https://github.com/caophuoclong/goh/compare/v1.2.0...v1.3.0) (2026-10-28)


### Features

* **doctor:** check the adapter and daemon version, add --test, --report, logs and specs --missing ([596693d](https://github.com/caophuoclong/goh/commit/596693d0d7aec4ff8555912d5a8271b1c2f5e0f8))
* richer goh doctor, daemon log, and 39 more bundled specs ([24ed044](https://github.com/caophuoclong/goh/commit/24ed044f08bcc5e38bd5df22ce659c8b77058a71))
* **specs:** bundle 39 more common commands ([3731440](https://github.com/caophuoclong/goh/commit/3731440ae26b5f95a1b47b3898fd7fbce4d6e46c))

## [1.2.0](https://github.com/caophuoclong/goh/compare/v1.1.3...v1.2.0) (2026-10-28)


### Features

* **spec:** suggest package names for brew, npm, pnpm, yarn, bun, cargo, pip and uv ([8246a74](https://github.com/caophuoclong/goh/commit/8246a7427c4efaee3757482bb30fc09199307fc2))
* **spec:** suggest package names for brew, npm, pnpm, yarn, bun, cargo, pip and uv ([c960b86](https://github.com/caophuoclong/goh/commit/c960b8686dc5999cb617abb10d14876ecc04e2ec))

## [1.1.3](https://github.com/caophuoclong/goh/compare/v1.1.2...v1.1.3) (2026-10-28)


### Bug fixes

* **anchor:** fall back to the terminal's host app when Claude hides its accessibility tree ([f022a4b](https://github.com/caophuoclong/goh/commit/f022a4bf2f269b7e5120cb33c053ceecf757e416))
* zsh cd alias and redraw fixes, daemon upgrade detection, Claude popup anchor ([3d80c4b](https://github.com/caophuoclong/goh/commit/3d80c4bb4055bac5089569182cb893708b671768))

## [1.1.2](https://github.com/caophuoclong/goh/compare/v1.1.1...v1.1.2) (2026-10-28)


### Bug fixes

* cd with a zoxide alias, Tab redraw and dimmed text in zsh ([2e818ab](https://github.com/caophuoclong/goh/commit/2e818ab2712d2113118430ca55ea2c139c6d5490))
* **core:** keep an alias's own spec when its expansion has none ([bacc726](https://github.com/caophuoclong/goh/commit/bacc726c6a9a03c3c9746717d36fdc28ef42ef06))
* **daemon:** recognise a daemon whose binary an upgrade replaced ([2193727](https://github.com/caophuoclong/goh/commit/2193727278e9e2124812a2fc60c8d5497e6870b3))
* **zsh:** do not dim accepted text with a suggestion's highlight ([dfb75a1](https://github.com/caophuoclong/goh/commit/dfb75a1c8ac480d4c8554156e11dca92404a0fa0))
* **zsh:** keep the line in place when a directory reopens the menu ([efe88c2](https://github.com/caophuoclong/goh/commit/efe88c2c435dcace4d507aad637121f7005b2d63))

## [1.1.1](https://github.com/caophuoclong/goh/compare/v1.1.0...v1.1.1) (2026-10-28)


### Bug fixes

* **zsh:** reopen the menu after accepting a directory ([e72d1c4](https://github.com/caophuoclong/goh/commit/e72d1c4764a7ac40e596a1d3c1568d0a03b519f6))

## [1.1.0](https://github.com/caophuoclong/goh/compare/v1.0.1...v1.1.0) (2026-10-27)


### Features

* goh setup adds the adapter to your shell file ([13d357a](https://github.com/caophuoclong/goh/commit/13d357a0af43f6dcb036e8c2cae42197f77d04ac))

## [1.0.1](https://github.com/caophuoclong/goh/compare/v1.0.0...v1.0.1) (2026-10-27)


### Bug fixes

* install.sh verifies the download against SHA256SUMS ([d360fc8](https://github.com/caophuoclong/goh/commit/d360fc893d9439ec2e277b942ab280dfd83cf5b4))
