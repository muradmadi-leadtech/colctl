# Changelog

## [2.8.0](https://github.com/muradmadi-leadtech/colctl/compare/v2.7.1...v2.8.0) (2026-12-01)


### Features

* **tui:** an Agents tab with each agent's model and profiles ([#157](https://github.com/muradmadi-leadtech/colctl/issues/157)) ([d4f67eb](https://github.com/muradmadi-leadtech/colctl/commit/d4f67ebb5d29ac0790d2f58440eff61d659e3e71))


### Bug Fixes

* **convert:** carry an agent's model and effort to Codex ([#155](https://github.com/muradmadi-leadtech/colctl/issues/155)) ([8215ef8](https://github.com/muradmadi-leadtech/colctl/commit/8215ef891659faea06f2dcf18e2df7d0792cad14))

## [2.7.1](https://github.com/muradmadi-leadtech/colctl/compare/v2.7.0...v2.7.1) (2026-11-19)


### Bug Fixes

* **packaging:** copy wrapped plugins instead of linking them ([#153](https://github.com/muradmadi-leadtech/colctl/issues/153)) ([a85884e](https://github.com/muradmadi-leadtech/colctl/commit/a85884e0d362d5e8a236a87d13c8fcfbff7133e1))

## [2.7.0](https://github.com/muradmadi-leadtech/colctl/compare/v2.6.1...v2.7.0) (2026-11-18)


### Features

* **commands:** keep slash commands in every Claude and Codex profile ([#149](https://github.com/muradmadi-leadtech/colctl/issues/149)) ([7fa9d72](https://github.com/muradmadi-leadtech/colctl/commit/7fa9d72f62783057cba7d175466dfb6ace6e2511))
* **config:** declare MCP servers once with per-profile overrides ([#144](https://github.com/muradmadi-leadtech/colctl/issues/144)) ([32ed690](https://github.com/muradmadi-leadtech/colctl/commit/32ed690b72c8a93609a07da9017cb511caa2de31))
* **hooks:** carry ~/.colctl/hooks to every profile in colctl's own plugin ([#150](https://github.com/muradmadi-leadtech/colctl/issues/150)) ([150acdf](https://github.com/muradmadi-leadtech/colctl/commit/150acdfc3dbc2ffc25f581709229771ce56a117b))
* **mcp:** add mcp, rm mcp, sync --replace-mcp and adopt for MCP servers ([#147](https://github.com/muradmadi-leadtech/colctl/issues/147)) ([1a487f3](https://github.com/muradmadi-leadtech/colctl/commit/1a487f34ee5cb64721f647ac9ce7f938750e759a))
* **mcp:** adopt one MCP server from every profile, and document the whole setup ([#152](https://github.com/muradmadi-leadtech/colctl/issues/152)) ([9740cf5](https://github.com/muradmadi-leadtech/colctl/commit/9740cf50889b449f49cefe021ab3efea3e83b670))
* **mcp:** keep secrets out of ~/.colctl with env and keychain references ([#148](https://github.com/muradmadi-leadtech/colctl/issues/148)) ([3c62dcf](https://github.com/muradmadi-leadtech/colctl/commit/3c62dcf2a6d6d1f0b3bcbac28ba8c3e510f23414))
* **sync:** keep MCP servers in every Claude and Codex profile ([#146](https://github.com/muradmadi-leadtech/colctl/issues/146)) ([0d21879](https://github.com/muradmadi-leadtech/colctl/commit/0d21879ee626f1f111a321a760faacd65e7dcd69))
* **tui:** show MCP servers and commands in Items, and add from a typed line ([#151](https://github.com/muradmadi-leadtech/colctl/issues/151)) ([3a75a31](https://github.com/muradmadi-leadtech/colctl/commit/3a75a31d88b1c32efc305d8a452ae8d81f48d423))

## [2.6.1](https://github.com/muradmadi-leadtech/colctl/compare/v2.6.0...v2.6.1) (2026-11-15)


### Bug Fixes

* **sync:** install every source plugin from colctl's own marketplace ([#137](https://github.com/muradmadi-leadtech/colctl/issues/137)) ([b36c222](https://github.com/muradmadi-leadtech/colctl/commit/b36c222d58bdc226deb573bdfff5c903b354dbb2))

## [2.6.0](https://github.com/muradmadi-leadtech/colctl/compare/v2.5.1...v2.6.0) (2026-11-15)


### Features

* **core:** run rm, adopt, convert, refresh and marketplace refresh as core jobs ([#131](https://github.com/muradmadi-leadtech/colctl/issues/131)) ([5f2a790](https://github.com/muradmadi-leadtech/colctl/commit/5f2a790da2c6ed1d9d3eda1ca0c083b692b88a29))
* **tui:** add a command palette over every action ([#133](https://github.com/muradmadi-leadtech/colctl/issues/133)) ([093d70a](https://github.com/muradmadi-leadtech/colctl/commit/093d70ad4c963229d30c5afc3339cea6fa6e00cb))
* **tui:** open on the last saved status and refresh in the background ([#130](https://github.com/muradmadi-leadtech/colctl/issues/130)) ([d5a439c](https://github.com/muradmadi-leadtech/colctl/commit/d5a439c95e301b2b44a1f8cfbce81a352cae3a8f))
* **tui:** screens for rm, adopt, convert, refresh, marketplaces, developers and connectors ([#132](https://github.com/muradmadi-leadtech/colctl/issues/132)) ([65d1501](https://github.com/muradmadi-leadtech/colctl/commit/65d1501b0ddc81869929c2c2903b51a6614cd192))


### Bug Fixes

* group allowed-tools flags, print -v paths from home, retry busy executables, and name sync's fix ([#134](https://github.com/muradmadi-leadtech/colctl/issues/134)) ([8c1f05e](https://github.com/muradmadi-leadtech/colctl/commit/8c1f05e7f856874e71fd8185e87a1abc829a7bbb))
* **tui:** open a connector from what connectors found, and say when a Discover view is empty ([#135](https://github.com/muradmadi-leadtech/colctl/issues/135)) ([8851e20](https://github.com/muradmadi-leadtech/colctl/commit/8851e20d0bb26825b85370f0180db7f67822a7c0))


### Performance Improvements

* **review:** save each held version's check and read its files in one git process ([#128](https://github.com/muradmadi-leadtech/colctl/issues/128)) ([0016640](https://github.com/muradmadi-leadtech/colctl/commit/0016640a51911673da24f73875669be4e7b8f424))

## [2.5.1](https://github.com/muradmadi-leadtech/colctl/compare/v2.5.0...v2.5.1) (2026-11-15)


### Bug Fixes

* **sync:** install plugins from a reserved marketplace through colctl's own ([#122](https://github.com/muradmadi-leadtech/colctl/issues/122)) ([dcc3301](https://github.com/muradmadi-leadtech/colctl/commit/dcc3301d4dd84f76be23b9310e66b5575656d9e1))

## [2.5.0](https://github.com/muradmadi-leadtech/colctl/compare/v2.4.0...v2.5.0) (2026-11-14)


### Features

* **review:** lead with a recommendation, and flag malware patterns ([#116](https://github.com/muradmadi-leadtech/colctl/issues/116)) ([5496ed7](https://github.com/muradmadi-leadtech/colctl/commit/5496ed79c05bd497ac3b554ff8575b9be2418466))
* **tui:** arrows, an overview menu, a calmer wheel, search as you type, and runs that say why ([#117](https://github.com/muradmadi-leadtech/colctl/issues/117)) ([770bdc6](https://github.com/muradmadi-leadtech/colctl/commit/770bdc61f23c18cc84b19778e2285fd5cf41026c))


### Bug Fixes

* **sync:** update a source in Claude when its version didn't change ([#114](https://github.com/muradmadi-leadtech/colctl/issues/114)) ([058179e](https://github.com/muradmadi-leadtech/colctl/commit/058179e64e4899c9bb4221d9266e4d3a9e51de32))
* **tui:** one line per flagged file in a review summary ([#118](https://github.com/muradmadi-leadtech/colctl/issues/118)) ([4fe508e](https://github.com/muradmadi-leadtech/colctl/commit/4fe508e2c666b6925d9f88fc6c11c68a985f5370))

## [2.4.0](https://github.com/muradmadi-leadtech/colctl/compare/v2.3.0...v2.4.0) (2026-11-14)


### Features

* **search:** match plugin names fuzzily ([#102](https://github.com/muradmadi-leadtech/colctl/issues/102)) ([c2cdc7e](https://github.com/muradmadi-leadtech/colctl/commit/c2cdc7e3e84415316f3417d4fc30e6b572223b62))
* **tui:** discover, show and add ([#108](https://github.com/muradmadi-leadtech/colctl/issues/108)) ([ad1ed6d](https://github.com/muradmadi-leadtech/colctl/commit/ad1ed6dff82f6c3848e26486c15cb80b2203d0bf))
* **tui:** items across every profile ([#106](https://github.com/muradmadi-leadtech/colctl/issues/106)) ([d1fbc90](https://github.com/muradmadi-leadtech/colctl/commit/d1fbc903c740a2e10d9b277d78584c438df5dfce))
* **tui:** motion ([#109](https://github.com/muradmadi-leadtech/colctl/issues/109)) ([4d7c5c3](https://github.com/muradmadi-leadtech/colctl/commit/4d7c5c31a265b64dcd771a284ba49e8e869ca3ea))
* **tui:** overview and profiles, with sync ([#105](https://github.com/muradmadi-leadtech/colctl/issues/105)) ([e8d2931](https://github.com/muradmadi-leadtech/colctl/commit/e8d2931a78f2856d3c5bfc70e8d0211a0d8bbae3))
* **tui:** parity with the CLI, every edge case, and the docs ([#110](https://github.com/muradmadi-leadtech/colctl/issues/110)) ([06233ea](https://github.com/muradmadi-leadtech/colctl/commit/06233ea557c7792eaf23d071604cdfcd91284423))
* **tui:** review, approve and reject ([#107](https://github.com/muradmadi-leadtech/colctl/issues/107)) ([ee47cf2](https://github.com/muradmadi-leadtech/colctl/commit/ee47cf2f12270146d03d49d19fc3ec63355c67f9))
* **tui:** the full-screen shell ([#104](https://github.com/muradmadi-leadtech/colctl/issues/104)) ([3ae7886](https://github.com/muradmadi-leadtech/colctl/commit/3ae78863ca46695f4503637aa1a1128065722eeb))


### Bug Fixes

* **tui:** say when it's loading, and smoke-test polish ([#111](https://github.com/muradmadi-leadtech/colctl/issues/111)) ([a100c5e](https://github.com/muradmadi-leadtech/colctl/commit/a100c5ee40d34342571313c96ba929a857fa0390))
* **tui:** show a run's failure, not only its first verdict ([#112](https://github.com/muradmadi-leadtech/colctl/issues/112)) ([b05b60f](https://github.com/muradmadi-leadtech/colctl/commit/b05b60f2ed93bb8836fa7eee092440db6bacc5d3))

## [2.3.0](https://github.com/muradmadi-leadtech/colctl/compare/v2.2.1...v2.3.0) (2026-11-13)


### Features

* **config:** record conversions ([#87](https://github.com/muradmadi-leadtech/colctl/issues/87)) ([22cc5a8](https://github.com/muradmadi-leadtech/colctl/commit/22cc5a8e03f3bd9b00713246676189da4ca1fa13))
* **convert:** hold a Codex package for review ([#88](https://github.com/muradmadi-leadtech/colctl/issues/88)) ([cbc3ddc](https://github.com/muradmadi-leadtech/colctl/commit/cbc3ddcf2b59d29dfbf2fa370e40ac697db2f611))
* **convert:** install conversions in Codex profiles ([#89](https://github.com/muradmadi-leadtech/colctl/issues/89)) ([3ae9339](https://github.com/muradmadi-leadtech/colctl/commit/3ae933995b94aec13dfeb7a027dbd1349794d702))
* **convert:** review a converted source's update with its Codex package ([#90](https://github.com/muradmadi-leadtech/colctl/issues/90)) ([c0b2d04](https://github.com/muradmadi-leadtech/colctl/commit/c0b2d043efa05a6665f2a3122c723a39147ce857))
* **repackage:** build a Codex package from a Claude plugin ([#84](https://github.com/muradmadi-leadtech/colctl/issues/84)) ([4c0f606](https://github.com/muradmadi-leadtech/colctl/commit/4c0f60683a20bbd0fbeba1f5cb6919406861e8db))
* **repackage:** carry over the hooks Codex runs ([#85](https://github.com/muradmadi-leadtech/colctl/issues/85)) ([2d2fd46](https://github.com/muradmadi-leadtech/colctl/commit/2d2fd463c3b112a9a2dee4d7ef35cdded0766b60))


### Bug Fixes

* **repackage:** carry only what Codex reads when there are no hooks ([#92](https://github.com/muradmadi-leadtech/colctl/issues/92)) ([9c89447](https://github.com/muradmadi-leadtech/colctl/commit/9c8944754ecd7bf9dc9df4cd592d7b41fe2c8f91))

## [2.2.1](https://github.com/muradmadi-leadtech/colctl/compare/v2.2.0...v2.2.1) (2026-11-13)


### Bug Fixes

* **output:** profile lines by kind, alike paths, a welcome help ([#79](https://github.com/muradmadi-leadtech/colctl/issues/79)) ([05ca0cd](https://github.com/muradmadi-leadtech/colctl/commit/05ca0cda946fd24ca9bcce51cf7ca24e3ff89dd8))

## [2.2.0](https://github.com/muradmadi-leadtech/colctl/compare/v2.1.2...v2.2.0) (2026-11-13)


### Features

* ask only when it helps, and give every command the same look ([#74](https://github.com/muradmadi-leadtech/colctl/issues/74)) ([38114c5](https://github.com/muradmadi-leadtech/colctl/commit/38114c53ef237477569450e438f923f4a0668c5f))
* grouped help with examples, and shell completions ([#75](https://github.com/muradmadi-leadtech/colctl/issues/75)) ([6499f12](https://github.com/muradmadi-leadtech/colctl/commit/6499f125f1b30ed7cf2e9f049f01263bab8dff30))
* one output layer, global output flags, and errors that say what to do ([#68](https://github.com/muradmadi-leadtech/colctl/issues/68)) ([162b1a4](https://github.com/muradmadi-leadtech/colctl/commit/162b1a40d3f16c0b004b1eb3fd4f0058fab055c6))
* running commands show live progress and say what they did ([#73](https://github.com/muradmadi-leadtech/colctl/issues/73)) ([2e393ef](https://github.com/muradmadi-leadtech/colctl/commit/2e393efdb85179e5bc8406d914f2939ad54779cb))
* snapshot every command's output, fit any width, and document the output system ([#76](https://github.com/muradmadi-leadtech/colctl/issues/76)) ([a14f120](https://github.com/muradmadi-leadtech/colctl/commit/a14f1204d465b9ce556891f60b26a9fd0c6c60a5))
* status leads with a verdict, shows only what needs attention, and lists everything with --all ([#72](https://github.com/muradmadi-leadtech/colctl/issues/72)) ([b660edb](https://github.com/muradmadi-leadtech/colctl/commit/b660edb68e4c265003b7910e6173767bbf2c1b9c))


### Bug Fixes

* keep short ids whole next to long ones, and start stacked outcomes on the profile line ([#77](https://github.com/muradmadi-leadtech/colctl/issues/77)) ([716cc66](https://github.com/muradmadi-leadtech/colctl/commit/716cc6619d1401425e238eb96d817dd33ba525ff))

## [2.1.2](https://github.com/muradmadi-leadtech/colctl/compare/v2.1.1...v2.1.2) (2026-11-13)


### Bug Fixes

* give Codex wrapper marketplaces a local folder source ([#69](https://github.com/muradmadi-leadtech/colctl/issues/69)) ([d41493d](https://github.com/muradmadi-leadtech/colctl/commit/d41493da617fd8b420ffa1a66e3f91620dbc0759))

## [2.1.1](https://github.com/muradmadi-leadtech/colctl/compare/v2.1.0...v2.1.1) (2026-11-13)


### Bug Fixes

* install source plugins from the pinned clone even when the repo's manifest points elsewhere ([#66](https://github.com/muradmadi-leadtech/colctl/issues/66)) ([1a9a76e](https://github.com/muradmadi-leadtech/colctl/commit/1a9a76ed56362626b4338d41985cd26ddf7972c2))

## [2.1.0](https://github.com/muradmadi-leadtech/colctl/compare/v2.0.0...v2.1.0) (2026-11-13)


### Features

* add a source plugin straight from a search result ([#60](https://github.com/muradmadi-leadtech/colctl/issues/60)) ([4b295e9](https://github.com/muradmadi-leadtech/colctl/commit/4b295e9b78b4162e30ef669c7331a9abd23b2db4))
* list and refresh marketplaces, and search Codex connectors ([#59](https://github.com/muradmadi-leadtech/colctl/issues/59)) ([6a69346](https://github.com/muradmadi-leadtech/colctl/commit/6a6934611b18fed552bc7e1a0dfef2ff652dc852))
* merge, match and rank catalog entries ([#57](https://github.com/muradmadi-leadtech/colctl/issues/57)) ([f48c9a0](https://github.com/muradmadi-leadtech/colctl/commit/f48c9a0aba028da70e7bf746a185d785cc852fc4))
* read every plugin catalog the harnesses keep ([#55](https://github.com/muradmadi-leadtech/colctl/issues/55)) ([d981e43](https://github.com/muradmadi-leadtech/colctl/commit/d981e433cf79fe6fb876888f4e4a1e18721f92c3))
* search, show and browse developers across every catalog ([#58](https://github.com/muradmadi-leadtech/colctl/issues/58)) ([93dd67c](https://github.com/muradmadi-leadtech/colctl/commit/93dd67cfef1d53868727081bc09837156d2e529b))


### Bug Fixes

* use a plugin's own name, its source's version, and exit quietly on a closed pipe ([#62](https://github.com/muradmadi-leadtech/colctl/issues/62)) ([43f4005](https://github.com/muradmadi-leadtech/colctl/commit/43f400522313acb1cb52e964311212c4552378ac))

## [2.0.0](https://github.com/muradmadi-leadtech/colctl/compare/v1.2.1...v2.0.0) (2026-11-12)


### ⚠ BREAKING CHANGES

* status shows pending reviews and marks list plugins unreviewed ([#49](https://github.com/muradmadi-leadtech/colctl/issues/49))
* refresh holds changed origins for review instead of copying them ([#45](https://github.com/muradmadi-leadtech/colctl/issues/45))
* update holds new commits for review instead of installing them ([#44](https://github.com/muradmadi-leadtech/colctl/issues/44))

### Features

* approve held candidates exactly as reviewed ([#47](https://github.com/muradmadi-leadtech/colctl/issues/47)) ([657b84b](https://github.com/muradmadi-leadtech/colctl/commit/657b84bde2708210538cfbdbc6f25fc7f1d235ba))
* flag risky changes in held candidates ([#42](https://github.com/muradmadi-leadtech/colctl/issues/42)) ([5602c1f](https://github.com/muradmadi-leadtech/colctl/commit/5602c1fdb42a9236aec1963597c65802cd1c6171))
* refresh holds changed origins for review instead of copying them ([#45](https://github.com/muradmadi-leadtech/colctl/issues/45)) ([2531791](https://github.com/muradmadi-leadtech/colctl/commit/2531791d718c3148ff32d13d19f8416d65eac8d5))
* reject held candidates and drop them when an item is removed ([#48](https://github.com/muradmadi-leadtech/colctl/issues/48)) ([40f60b9](https://github.com/muradmadi-leadtech/colctl/commit/40f60b94e30e3f5cf72685a4f76b67883cda9d0c))
* review held candidates with their diff and risk flags ([#46](https://github.com/muradmadi-leadtech/colctl/issues/46)) ([272edd9](https://github.com/muradmadi-leadtech/colctl/commit/272edd9cd41cda642d0e5ec996be381a82c9434f))
* status shows pending reviews and marks list plugins unreviewed ([#49](https://github.com/muradmadi-leadtech/colctl/issues/49)) ([2fd67b8](https://github.com/muradmadi-leadtech/colctl/commit/2fd67b82989a9f41f5feed5feb33ed6159423a49))
* store held candidates and keep their commits ([#41](https://github.com/muradmadi-leadtech/colctl/issues/41)) ([f934fca](https://github.com/muradmadi-leadtech/colctl/commit/f934fca726d5d2f2f45aa214b5f4e34dc76c59df))
* update holds new commits for review instead of installing them ([#44](https://github.com/muradmadi-leadtech/colctl/issues/44)) ([b0ba530](https://github.com/muradmadi-leadtech/colctl/commit/b0ba530cbd16456bf2b1afbf12d1a2333a0a5712))

## [1.2.1](https://github.com/muradmadi-leadtech/colctl/compare/v1.2.0...v1.2.1) (2026-11-12)


### Bug Fixes

* adopt plugins already in a list when their source is known ([#35](https://github.com/muradmadi-leadtech/colctl/issues/35)) ([995f16e](https://github.com/muradmadi-leadtech/colctl/commit/995f16eab2c9a070f1764e7cf6e85be242ea9bd1))
* commit the plugins/ ignore rule on the first sync ([#37](https://github.com/muradmadi-leadtech/colctl/issues/37)) ([6d45ea7](https://github.com/muradmadi-leadtech/colctl/commit/6d45ea7f86b0cfb77096146fbcfdbf1e22753004))

## [1.2.0](https://github.com/muradmadi-leadtech/colctl/compare/v1.1.0...v1.2.0) (2026-11-12)


### Features

* add, remove, update and adopt source plugins ([#31](https://github.com/muradmadi-leadtech/colctl/issues/31)) ([93bbae9](https://github.com/muradmadi-leadtech/colctl/commit/93bbae9be6bff1b58614ac4ca0a9f6315a29b076))
* declare source plugins in config ([#24](https://github.com/muradmadi-leadtech/colctl/issues/24)) ([ed70f3a](https://github.com/muradmadi-leadtech/colctl/commit/ed70f3a6fa4f4ecf0586fe0e0e1d4c1495b8bab7))
* detect plugin packaging and write missing manifests ([#27](https://github.com/muradmadi-leadtech/colctl/issues/27)) ([9843eba](https://github.com/muradmadi-leadtech/colctl/commit/9843eba185bfd19b10c663db0648f047be0deefc))
* find where an installed plugin comes from ([#29](https://github.com/muradmadi-leadtech/colctl/issues/29)) ([efe7b55](https://github.com/muradmadi-leadtech/colctl/commit/efe7b5534398470cef6097bdbc49b25d718ed915))
* install source plugins from their clone in every harness ([#30](https://github.com/muradmadi-leadtech/colctl/issues/30)) ([9eb339a](https://github.com/muradmadi-leadtech/colctl/commit/9eb339a90e2aad92c9d65f43cf08cf0eb7417aca))
* keep source plugin clones at their pin ([#25](https://github.com/muradmadi-leadtech/colctl/issues/25)) ([154aaf1](https://github.com/muradmadi-leadtech/colctl/commit/154aaf1180f26c64d9e6b76fdba8bda81a9d60ff))


### Bug Fixes

* leave project-scoped plugins alone and show pending replacements ([#33](https://github.com/muradmadi-leadtech/colctl/issues/33)) ([0236f7d](https://github.com/muradmadi-leadtech/colctl/commit/0236f7d5dae0ac0b80ebf8cf899fd31e598d3eac))

## [1.1.0](https://github.com/muradmadi-leadtech/colctl/compare/v1.0.0...v1.1.0) (2026-11-12)


### Features

* add codex and agents harness kinds and a codex plugin list ([#15](https://github.com/muradmadi-leadtech/colctl/issues/15)) ([19440c2](https://github.com/muradmadi-leadtech/colctl/commit/19440c2ab25ae1f441839840dd90abeb566546a9))
* codex commands, taking over linked skills, and refresh ([#19](https://github.com/muradmadi-leadtech/colctl/issues/19)) ([cd0475e](https://github.com/muradmadi-leadtech/colctl/commit/cd0475e833eca126ce876cdaa926eb3e65eb65a7))
* convert agents to codex custom agents ([#14](https://github.com/muradmadi-leadtech/colctl/issues/14)) ([b702013](https://github.com/muradmadi-leadtech/colctl/commit/b702013387158b7e1b4051b8ff018cb210084ad2))
* read codex profiles and the shared agents folder ([#17](https://github.com/muradmadi-leadtech/colctl/issues/17)) ([cf30b38](https://github.com/muradmadi-leadtech/colctl/commit/cf30b383434acd6eb691f5fdb2bd5f30fa5da309))
* sync codex profiles and the shared agents folder ([#18](https://github.com/muradmadi-leadtech/colctl/issues/18)) ([f526e4e](https://github.com/muradmadi-leadtech/colctl/commit/f526e4e9fa9555b9ea518fba8041997bb7ec7000))

## [1.0.0](https://github.com/muradmadi-leadtech/colctl/compare/v0.1.0...v1.0.0) (2026-11-12)


### Features

* add the config, state, filesystem and git core ([#2](https://github.com/muradmadi-leadtech/colctl/issues/2)) ([c4952ac](https://github.com/muradmadi-leadtech/colctl/commit/c4952ac48a4b540078198f8cabe2c37d86969d0a))
* sync claude profiles with init, status, sync, add, rm and adopt ([#4](https://github.com/muradmadi-leadtech/colctl/issues/4)) ([0b930bf](https://github.com/muradmadi-leadtech/colctl/commit/0b930bf92292b698bfeecfa3c75114a2756cd966))


### Bug Fixes

* never read a skill's clone url as a git option ([#7](https://github.com/muradmadi-leadtech/colctl/issues/7)) ([21d966c](https://github.com/muradmadi-leadtech/colctl/commit/21d966cd69b6efde9249002ae57d6a29bfcb9112))
