# <a href='https://github.com/mrjackwills/mealpedant_api/releases/tag/v2.2.1'>v2.2.1</a>
### 2026-12-15

### Chores
+ .devcontainer updated, [d5b5a928](https://github.com/mrjackwills/mealpedant_api/commit/d5b5a9282f7a8f83fce1853bbc31b040c3986460)
+ cargo fmt, [0342deab](https://github.com/mrjackwills/mealpedant_api/commit/0342deab86d897402d6489c26bcedb16f8a2481d)
+ dependencies updated, [eae2979b](https://github.com/mrjackwills/mealpedant_api/commit/eae2979b64b795b8053afea8394954a7bd34d5f5)
+ Rust version bump, [baed2f6e](https://github.com/mrjackwills/mealpedant_api/commit/baed2f6ea9364d6f5750913de302788d77bbf587)
+ upgrade to PostgreSQL 19, [f62a3adb](https://github.com/mrjackwills/mealpedant_api/commit/f62a3adbee4c0bc8719ed90c15e969ab4a4dbac6)
+ workflow updated, [1ab682ae](https://github.com/mrjackwills/mealpedant_api/commit/1ab682ae5ca1361cab6eed192b5a632da3cd8e1d)

### Features
+ add TTL to ip useragent cache, [1f74317f](https://github.com/mrjackwills/mealpedant_api/commit/1f74317fa262fa9878a26e66c69b9bc572b76bdd)
+ Dave photos private header, [99f52055](https://github.com/mrjackwills/mealpedant_api/commit/99f520556e4c78308dff5ec79e3c967fea42702d)
+ postgres Docker alpine bump, [d31fe147](https://github.com/mrjackwills/mealpedant_api/commit/d31fe147b108dd240030ffe57c51e3e2f32e7499)
+ random sleep on invalid login, [bb62d649](https://github.com/mrjackwills/mealpedant_api/commit/bb62d64934437805f8f13173160c5f54ba876968)
+ refactor person aspect of meal query, [5d11ef1d](https://github.com/mrjackwills/mealpedant_api/commit/5d11ef1d4d611e51d8a0cc940d6efaf1fad70137)
+ upgrade to postgres 19, [a219e42e](https://github.com/mrjackwills/mealpedant_api/commit/a219e42e9caca6aff6a1700f0845c524752a82c9)

### Fixes
+ admin reset password, [da49de27](https://github.com/mrjackwills/mealpedant_api/commit/da49de27d9e5e1be11c013e80990e9286c549c07)
+ clean up partial photo saves, [31e36f24](https://github.com/mrjackwills/mealpedant_api/commit/31e36f245c17f58fc1c7dbf0036a878e767cdaea)
+ cookie Domain parsing, [5fe08906](https://github.com/mrjackwills/mealpedant_api/commit/5fe08906b7fe20e557610822e5766898c9ab3f1a)
+ cookie stripping, [7469ce3a](https://github.com/mrjackwills/mealpedant_api/commit/7469ce3af040435e5765f2b471e346ce965e68bb)
+ date deserialize only allow hyphens & no dates in the future, [bda4efbc](https://github.com/mrjackwills/mealpedant_api/commit/bda4efbce734ff992739f8c26fd6eed7b814a6a5)
+ init_db errors, [a4247b75](https://github.com/mrjackwills/mealpedant_api/commit/a4247b754a19bfd87c909f71dddf99bb603f6b43)
+ invalid login query logic when no 2fa, [94f6e131](https://github.com/mrjackwills/mealpedant_api/commit/94f6e1310a9e4aa9a2ba00ec0ad32fbb017a59a3)
+ ipv6 ratelimit fix, [4b1ba7ac](https://github.com/mrjackwills/mealpedant_api/commit/4b1ba7ac1f7fc23207cd71cb05108f9aaac4a692)
+ model_meal query!, [e9598ed3](https://github.com/mrjackwills/mealpedant_api/commit/e9598ed37a7181b3e5e37eb62f87d619c8366ed8)
+ password reset logic, [07f1ab08](https://github.com/mrjackwills/mealpedant_api/commit/07f1ab0816d86144e6c6b03de8aec099f39dcbcd), [f23280b7](https://github.com/mrjackwills/mealpedant_api/commit/f23280b7b7ce083a51ed5402f29eca6142146f32)
+ patchmeal person overwrite, [9f4d517c](https://github.com/mrjackwills/mealpedant_api/commit/9f4d517c9a00297e07eef514927b590674ba1c91)
+ photoname deserializing, [1eac8353](https://github.com/mrjackwills/mealpedant_api/commit/1eac8353e52d857d483b567f9c3b1bed84e5a56c)
+ registration don't allow email is password, [9e25bea7](https://github.com/mrjackwills/mealpedant_api/commit/9e25bea70c7529476f06df98878b41ba55055bbd)
+ remove duplicate meal response struct, [02ad9ab2](https://github.com/mrjackwills/mealpedant_api/commit/02ad9ab2ef71610ff935a1c0fdebfc9fb42e9bd1)
+ secure temporary pgpass handling for pg_dump, [0131d7fe](https://github.com/mrjackwills/mealpedant_api/commit/0131d7fee3146e36fa660ae9fcca5dd1bd74f224)
+ use InvalidValue for Person From error, [fcd0746c](https://github.com/mrjackwills/mealpedant_api/commit/fcd0746c89cd2287614085cc9cc94c008b304e33)
+ use NotFound instead of InvalidValue for meal base_patch, [36cd3a26](https://github.com/mrjackwills/mealpedant_api/commit/36cd3a265f7fcddafda11f95f90364dd69b592f9)
+ validate meal photo pairs and trimmed string length, [0d178f82](https://github.com/mrjackwills/mealpedant_api/commit/0d178f82a638f033bd275f537ac3c3b90b76e630)
+ watermark location saturating sub, [e9325308](https://github.com/mrjackwills/mealpedant_api/commit/e932530870adb8d0c98abbca3651bc3fe234d23b)
+ dangling photo on meal delete, [805f4bfb](https://github.com/mrjackwills/mealpedant_api/commit/805f4bfb8552a8c402321bdd07ce17a45aeb3412)

### Refactors
+ Admin AllUsers query, [66f595fb](https://github.com/mrjackwills/mealpedant_api/commit/66f595fbb57baa9b5111fafbbfa6a52f522e5319)
+ model_food get_all use Hashmap Rather than vec.iter(), [ba80925e](https://github.com/mrjackwills/mealpedant_api/commit/ba80925e8322ff63814138b2760ee561af1e69cc)
+ Redis docker setup, [eb83b4db](https://github.com/mrjackwills/mealpedant_api/commit/eb83b4dbaab33d46afbcc64b8c6c9bd51de1c9c1)

### Tests
+ api_router_admin_session_param_get_session, [8732d17c](https://github.com/mrjackwills/mealpedant_api/commit/8732d17cab1743c97c4db7a312ab0813579331bd)

# <a href='https://github.com/mrjackwills/mealpedant_api/releases/tag/v2.2.0'>v2.2.0</a>
### 2026-08-27

### Chores
+ .gitignore updated, [7a354cb9](https://github.com/mrjackwills/mealpedant_api/commit/7a354cb9f8e95260e609cf160865f6ffee8a3ba2)
+ dependencies updated, [a20c945f](https://github.com/mrjackwills/mealpedant_api/commit/a20c945f69fd2e1a322c9694d1915c2485d56aba)
+ Rust version bump, [82a93051](https://github.com/mrjackwills/mealpedant_api/commit/82a93051a378d4235ec1d823ce36356c96f50409)
+ GitHub workflow updated, [4f6995ab](https://github.com/mrjackwills/mealpedant_api/commit/4f6995ab275027895d6353cf1ab5506aa5bb4332)

### Features
+ log rotation, domain_env, [3fd6676d](https://github.com/mrjackwills/mealpedant_api/commit/3fd6676d8446216b337f5e6285a77c156d583328)
+ require auth for 2FA backup codes, [c6a91204](https://github.com/mrjackwills/mealpedant_api/commit/c6a91204eb134066e9025a6e87858fdff5c42495)
+ require password on 2fa alwaysrequired, [cdc6dc1e](https://github.com/mrjackwills/mealpedant_api/commit/cdc6dc1e62a66e6df4494b378510631345dfb5eb)
+ update postgres container settings, [752d1fb9](https://github.com/mrjackwills/mealpedant_api/commit/752d1fb962d2bfc2f9c8fa39c737d1d4b44e5024)
+ update redis container settings, [56c6bf4b](https://github.com/mrjackwills/mealpedant_api/commit/56c6bf4b82f9aab2b11ff525fe610b829db81d29), [5c071261](https://github.com/mrjackwills/mealpedant_api/commit/5c071261f9feb09381dd43a83a2c59cfd4a7299e)
+ use single DB connection pool(s), [f575fa70](https://github.com/mrjackwills/mealpedant_api/commit/f575fa70441fe3be592938b908fadf2127775f16)
+ improve webp quality, [94ed5590](https://github.com/mrjackwills/mealpedant_api/commit/94ed55904d9c850cbaf701a92df80973e3c886cb)

### Fixes
+ add ttl to user session set, [2b649f08](https://github.com/mrjackwills/mealpedant_api/commit/2b649f0877dbd2ad61861fa45fc4bb577317b15d)
+ improve converted image, [fd1689af](https://github.com/mrjackwills/mealpedant_api/commit/fd1689afafb5c7787970d385d861dc5ed49618ab)
+ macro typo, [bb74552a](https://github.com/mrjackwills/mealpedant_api/commit/bb74552afa2e9d9094f60b1ff0b6f8e9bd047d08)
+ ratelimit, [c9688ae9](https://github.com/mrjackwills/mealpedant_api/commit/c9688ae945fcdfc416bdc408e16662280bbb6323)

### Refactors
+ remove reduduant code, [4b447c45](https://github.com/mrjackwills/mealpedant_api/commit/4b447c4557e1506c015385687dce7803c5b35a51), [efc08faf](https://github.com/mrjackwills/mealpedant_api/commit/efc08fafb8846d6a5fa3cc1bfeb938525ca31c08)
+ auth code refactored, [33787f9f](https://github.com/mrjackwills/mealpedant_api/commit/33787f9f026f5dc3027394330a60636dbaef5843)
+ dead code removed, [1c0d95b3](https://github.com/mrjackwills/mealpedant_api/commit/1c0d95b32f0118fbfd1c9f34541e7e305673c80d)

# <a href='https://github.com/mrjackwills/mealpedant_api/releases/tag/v2.1.4'>v2.1.4</a>
### 2026-07-16

### Chores
+ file_location photo_converted/original changed, [a029cb47](https://github.com/mrjackwills/mealpedant_api/commit/a029cb47c5cec68a358e5bd03f287bc38582801a)
+ linting, [4c510031](https://github.com/mrjackwills/mealpedant_api/commit/4c5100313951d059a7027c9e9b83db3e3d3a6dce)
+ Rust version bump, [6299e625](https://github.com/mrjackwills/mealpedant_api/commit/6299e625c4a9df6f9cf75ff3b76007ce6718d485)
+ .devcontainer updated, [4e7e29eb](https://github.com/mrjackwills/mealpedant_api/commit/4e7e29eb306399c35862477b9e148674c551a9ee)
+ dependencies updated, [c93bd6f2](https://github.com/mrjackwills/mealpedant_api/commit/c93bd6f2380a9459684daeab80e5cedb289e4a0a)

### Fixes
+ dockerfile photo location, [57faea0c](https://github.com/mrjackwills/mealpedant_api/commit/57faea0c8ae41bd6bfd0f163f4f5de33ec005d52)

# <a href='https://github.com/mrjackwills/mealpedant_api/releases/tag/v2.1.3'>v2.1.3</a>
### 2026-04-28

### Chores
+ dependencies updated, [cd47aa6e](https://github.com/mrjackwills/mealpedant_api/commit/cd47aa6ed8f665022a936616c3fa19f43794ad86)
+ Dockerfile Ubuntu bump, [37b488b6](https://github.com/mrjackwills/mealpedant_api/commit/37b488b69dd03a4cd8aa52f6a52d1301dcb927ae)

### Tests
+ backup size updated, [a91dab40](https://github.com/mrjackwills/mealpedant_api/commit/a91dab4074678615f98b22b748b7dba69e073413)

# <a href='https://github.com/mrjackwills/mealpedant_api/releases/tag/v2.1.2'>v2.1.2</a>
### 2026-03-13

### Chores
+ redis dockerfile updated, [72b98fa6](https://github.com/mrjackwills/mealpedant_api/commit/72b98fa6b7c08e1940c12ec98b85d1cb870343a4)
+ dependencies updated, [b5beaa01](https://github.com/mrjackwills/mealpedant_api/commit/b5beaa01eace58245fe105b162007bac1b64094f), [8252f741](https://github.com/mrjackwills/mealpedant_api/commit/8252f7415a1aa5052adf8f3adcc7f5f6cec2e687)
+ GitHub workflow dependencies updated, [eda65cbd](https://github.com/mrjackwills/mealpedant_api/commit/eda65cbdc835ad7c73d776380ffe0b053fa33fb5)

# <a href='https://github.com/mrjackwills/mealpedant_api/releases/tag/v2.1.1'>v2.1.1</a>
### 2026-01-22

### Chores
+ dependencies updated, [f4f280d4](https://github.com/mrjackwills/mealpedant_api/commit/f4f280d41b521a9a118503e434796327696a146b)
+ Docker alpine bump, [f6c66ffa](https://github.com/mrjackwills/mealpedant_api/commit/f6c66ffa148cafd6f7b2d10091c7d31d9076528c)
+ GitHub workflow updated, [06bb598d](https://github.com/mrjackwills/mealpedant_api/commit/06bb598dfa6e69b1d730d2188cee1029abbc18e4)
+ linting, [a68ba03e](https://github.com/mrjackwills/mealpedant_api/commit/a68ba03e6040c3b4bbb4d0c13aab22bd2f926c39)

### Features
+ Cross.toml added, [89e6b26a](https://github.com/mrjackwills/mealpedant_api/commit/89e6b26ab72a44684c8ed348d5b114696d4fdc85)
+ main error handling, [6419f316](https://github.com/mrjackwills/mealpedant_api/commit/6419f3162fecf673ef18fed09fced816f9908245)

### Fixes
+ Cargo.toml linting fix, [4731ff21](https://github.com/mrjackwills/mealpedant_api/commit/4731ff219638b8854c068d8dd97885a83ec3b198)
+ remove docker logging limits, [038b6ddf](https://github.com/mrjackwills/mealpedant_api/commit/038b6ddf727826f7727ada05cd2bdb8b528fe54f)

### Tests
+ backup test filesize updated, [49ff4fd7](https://github.com/mrjackwills/mealpedant_api/commit/49ff4fd7571ce51ca99f95e78a993b15afa2423f)

# <a href='https://github.com/mrjackwills/mealpedant_api/releases/tag/v2.1.0'>v2.1.0</a>
### 2025-11-20

### Chores
+ .devcontainer updated, [6ebd7306](https://github.com/mrjackwills/mealpedant_api/commit/6ebd73065ebb08298bf63b631520795d0399c439)
+ dependencies updated, [7c12a02f](https://github.com/mrjackwills/mealpedant_api/commit/7c12a02f8162bb1fb654360ad84de3850f31851b)
+ migrations script updated, [75e08d1c](https://github.com/mrjackwills/mealpedant_api/commit/75e08d1cd1cca64ccd6aef78fc110049c4eaa3a2)
+ Postgres updated to version 18, [89798477](https://github.com/mrjackwills/mealpedant_api/commit/897984770bc48566458dbaad816b2f0445e14b27)
+ Rust 1.91 linting, [2b1b5a69](https://github.com/mrjackwills/mealpedant_api/commit/2b1b5a695e81b20d1bf9dfe39b05b260201b0e49)

### Features
+ save images two folders deep, [07e4bdb5](https://github.com/mrjackwills/mealpedant_api/commit/07e4bdb587d5ba1400fe865d1fc17e9d56b12e57)
+ use separate DB connections for each thread, [25cd12b1](https://github.com/mrjackwills/mealpedant_api/commit/25cd12b134957011930e51bbe7f215bf267c2e1a)
+ use webp for converted images, put all images in subfolders, [cadb996a](https://github.com/mrjackwills/mealpedant_api/commit/cadb996aa1c86eff7bc3e400e7f458284ea0cd3b)

### Fixes
+ create_release typo, [00c50353](https://github.com/mrjackwills/mealpedant_api/commit/00c5035306a8e5ab0e6fbaf116451ca9047a52c2)
+ dev Dockerfile ports & memory, [317380a3](https://github.com/mrjackwills/mealpedant_api/commit/317380a3ccfd3ec6b0c2d15b7c2f05e2a0a079e7)
+ email body tests, [476da34e](https://github.com/mrjackwills/mealpedant_api/commit/476da34e3f3c6b6eb0f5b28c8fcf63c6b477411b)
+ increase unauthed ratelimit, [2882e2b7](https://github.com/mrjackwills/mealpedant_api/commit/2882e2b78093777e86f943e5894607dd369e4b22)

### Refactors
+ tokio_try_join, [a00ec67a](https://github.com/mrjackwills/mealpedant_api/commit/a00ec67a6686960327d388b55b24858d5b389233)
+ change webp crate, [11ec2743](https://github.com/mrjackwills/mealpedant_api/commit/11ec27436de71144913f532176ac415bccd94f97)

### Tests
+ refactor static serve tests, [b229a870](https://github.com/mrjackwills/mealpedant_api/commit/b229a870a1c23775f6272c6f2606ddbc0e17b81b)

# <a href='https://github.com/mrjackwills/mealpedant_api/releases/tag/v2.0.6'>v2.0.6</a>
### 2025-09-24

#### Chores
+ dependencies updated, [a1d21a93](https://github.com/mrjackwills/mealpedant_api/commit/a1d21a9344fd907656188554848ad8ff4d363b74), [3ba7f753](https://github.com/mrjackwills/mealpedant_api/commit/3ba7f75338ce6275f02e8ecfb9dd88d61c822ca9)
+ create_release.sh updated, [fef3d647](https://github.com/mrjackwills/mealpedant_api/commit/fef3d6478649ce76370f5d77abc0015eb069965d), [138ed727](https://github.com/mrjackwills/mealpedant_api/commit/138ed7279ffc407b117ed15173119ffb19570469), [dd10fc59](https://github.com/mrjackwills/mealpedant_api/commit/dd10fc592c29ab56ce12c0c28f5d9e73c0a004a5)
+ GitHub workflow updated, [4e0ed136](https://github.com/mrjackwills/mealpedant_api/commit/4e0ed136f519fe03dcb879f48f299b57dbf0ae42), [72d6214a](https://github.com/mrjackwills/mealpedant_api/commit/72d6214ab525a91b13bea9cbba09859e8f522ac0)
+ Rust 1.90 linting, [114d0a27](https://github.com/mrjackwills/mealpedant_api/commit/114d0a2770c7f02dc37ce6fd98e989cd7b8852c5)

# <a href='https://github.com/mrjackwills/mealpedant_api/releases/tag/v2.0.5'>v2.0.5</a>
### 2025-08-12

### Chores
+ Docker alpine version bumped, [a7f9fa6f](https://github.com/mrjackwills/mealpedant_api/commit/a7f9fa6f1c615f5fa1aae065e10cc0515ac6fb5f)
+ dependencies updated, [33c61eac](https://github.com/mrjackwills/mealpedant_api/commit/33c61eacb570b38ee42a596202d8b62d3f405073)
+ Rust 1.89.0 linting, [72cdebe6](https://github.com/mrjackwills/mealpedant_api/commit/72cdebe622efe95904eb34fa40af773206d333b8)
+ if let chain, [872d2426](https://github.com/mrjackwills/mealpedant_api/commit/872d2426eef4ffcaed6d0440ea57ecedf2d7c361)

### Fixes
+ run.sh, [afcfeb4d](https://github.com/mrjackwills/mealpedant_api/commit/afcfeb4d07fc91e236e372b40d4a6b941d25d6c5)

# <a href='https://github.com/mrjackwills/mealpedant_api/releases/tag/v2.0.4'>v2.0.4</a>
### 2025-07-02

### Chores
+ dependencies updated, [ebfdebb7](https://github.com/mrjackwills/mealpedant_api/commit/ebfdebb7ddaef830af7139239854c680db23e3ff), [f06f3550](https://github.com/mrjackwills/mealpedant_api/commit/f06f3550dc035ae2d583c295407867132ed69de6)
+ run.sh & create_release.sh updated, [f703456d](https://github.com/mrjackwills/mealpedant_api/commit/f703456d7cd1c852f376ed3446272ef3ec9bba51)
+ _typos.toml updated, [ce9dd2a2](https://github.com/mrjackwills/mealpedant_api/commit/ce9dd2a29ed9e14339178867ab2ec1c8aa2080c0)

### Features
+ if let chains, [d1358755](https://github.com/mrjackwills/mealpedant_api/commit/d1358755ebeda8d4afd44f8951b5023d794069d1)

# <a href='https://github.com/mrjackwills/mealpedant_api/releases/tag/v2.0.3'>v2.0.3</a>
### 2025-05-23

### Chores
+ .devcontainer updated, [8a6c66e3](https://github.com/mrjackwills/mealpedant_api/commit/8a6c66e32e01b7fd7f0205128eae894d7d87a3fe)
+ api Dockerfile use Ubuntu 24.04, [bd94c38a](https://github.com/mrjackwills/mealpedant_api/commit/bd94c38a72f9989af73dd7087928d1450ce413ea)
+ dependencies updated, [0342611c](https://github.com/mrjackwills/mealpedant_api/commit/0342611c3fb27dea6410d0c821923b0542990e23)
+ dependencies updated, [ddaa7f40](https://github.com/mrjackwills/mealpedant_api/commit/ddaa7f4054ddb964d5708286e69cfbfe150adfb8)
+ dependencies updated, [e76cec40](https://github.com/mrjackwills/mealpedant_api/commit/e76cec4062cd39ae94638760c4bbfaabf62a48c0)

### Docs
+ readme updated, [869e1295](https://github.com/mrjackwills/mealpedant_api/commit/869e12958abd9afec0de8b2e16de837ff76e9017)

### Features
+ mimalloc, [71e6791a](https://github.com/mrjackwills/mealpedant_api/commit/71e6791a230fe8b9152b224ef7fc1494f815f7d2)
+ run migrations via run.sh, [4f20593b](https://github.com/mrjackwills/mealpedant_api/commit/4f20593b99ef35791143cce8e192d020cd4a0842)

### Fixes
+ postgres & redis ports, [f80b7d7c](https://github.com/mrjackwills/mealpedant_api/commit/f80b7d7c064865e6ee4ccd9e6df3f5f1841840d4)

# <a href='https://github.com/mrjackwills/mealpedant_api/releases/tag/v2.0.2'>v2.0.2</a>
### 2025-04-06

### Features
+ add dockerbuild to create_release.sh, [f6544032](https://github.com/mrjackwills/mealpedant_api/commit/f6544032babecf723f876655ae442453b00ea2d4)

# <a href='https://github.com/mrjackwills/mealpedant_api/releases/tag/v2.0.1'>v2.0.1</a>
### 2025-04-06

### Fixes
+ Dependency fix with mimalloc, [18f2a0bb](https://github.com/mrjackwills/mealpedant_api/commit/18f2a0bbbca32d334ae8b33a1a42d747902ee085)

# <a href='https://github.com/mrjackwills/mealpedant_api/releases/tag/v2.0.0'>v2.0.0</a>
### 2025-04-06

### Features
+ v2, What started off as a plan to make small refactors and update dependencies, ended up with a new frontend and backend implementations. Jack meals are now visible to none-authenticated users, and photos are served from internally rather than via nginx directly, [e32b2381](https://github.com/mrjackwills/mealpedant_api/commit/e32b23818c493823f622187f72decab72b7fb52f)

# <a href='https://github.com/mrjackwills/mealpedant_api/releases/tag/v1.5.16'>v1.5.16</a>
### 2025-01-13

### Chores
+ dependencies updated, [8723492c](https://github.com/mrjackwills/mealpedant_api/commit/8723492c94a64ff8ae09187d0f0719fcab212b71), [6c54f62a](https://github.com/mrjackwills/mealpedant_api/commit/6c54f62a0b761a6a42e26103b350126db0775aa4), [a63e5f80](https://github.com/mrjackwills/mealpedant_api/commit/a63e5f80ce09d47615e1e2b9106fac7fef50c544)
+ Rust 1.84 linting, [cf7b8d64](https://github.com/mrjackwills/mealpedant_api/commit/cf7b8d64f27ee18d36c2265c37b4d3e8047ddfdb)

# <a href='https://github.com/mrjackwills/mealpedant_api/releases/tag/v1.5.15'>v1.5.15</a>
### 2024-11-28

### Chores
+ dependencies updated, [96d8fde8](https://github.com/mrjackwills/mealpedant_api/commit/96d8fde82bde328425d19fd6339d608b61364d60)
+ Rust 1.83.0 linting, [5fe8a6e3](https://github.com/mrjackwills/mealpedant_api/commit/5fe8a6e317fcd48c6c0d4f163867f904e632df8c)

### Features
+ spawn api::serve, [87d72a84](https://github.com/mrjackwills/mealpedant_api/commit/87d72a841c24c3280e8e9b082d253574aa5d9abd)

# <a href='https://github.com/mrjackwills/mealpedant_api/releases/tag/v1.5.14'>v1.5.14</a>
### 2024-10-19

### Chores
+ .devcontainer updated, [1efd3b3f](https://github.com/mrjackwills/mealpedant_api/commit/1efd3b3ff61e4a7a8c6d5e3e1dfb48c485a53cc3)
+ C! clone macro, [5e86c8fd](https://github.com/mrjackwills/mealpedant_api/commit/5e86c8fdd7997ad7e450fb8ce1cf578b7d17952b)
+ create_release.sh & run.sh updated, [44b198ec](https://github.com/mrjackwills/mealpedant_api/commit/44b198ec7df2fad62b101e382b3844d0387ff268), [591225b5](https://github.com/mrjackwills/mealpedant_api/commit/591225b5021bf3679e5b7de83bcb38616e46d443)
+ dependencies updated, [1f02b8d9](https://github.com/mrjackwills/mealpedant_api/commit/1f02b8d916bb9b5ae33d1103746017d9e6162415), [62594f4a](https://github.com/mrjackwills/mealpedant_api/commit/62594f4a57b2435a0bb563838d80a6d486ddbcf6)

### Features
+ show run mode on start, [dfd90937](https://github.com/mrjackwills/mealpedant_api/commit/dfd909374ad270d8975776235e3edf3ba19ef383)
+ use S! macro, [0b4cd8c6](https://github.com/mrjackwills/mealpedant_api/commit/0b4cd8c6d33d376325e3d70d7c7023afe62db0b6)

### Fixes
+ chmod .sh files, [4e23c8b4](https://github.com/mrjackwills/mealpedant_api/commit/4e23c8b4338efe7c4b48b9240c98a43e6bf22c68)
+ cors unwrap(), use map_err, [67a5c2fd](https://github.com/mrjackwills/mealpedant_api/commit/67a5c2fd32b2824d49ee05d516ab43fb632df174)
+ postgres connection durations removed, [03abcb56](https://github.com/mrjackwills/mealpedant_api/commit/03abcb56bc7f350546133a99b5e0d140c0d23cb6)

### Refactors
+ double spaces removed, [f7ac11c6](https://github.com/mrjackwills/mealpedant_api/commit/f7ac11c66a39370a6e5df17e2e9ce2af1bbad7bc)
+ dead code removed, [fe4c6ba8](https://github.com/mrjackwills/mealpedant_api/commit/fe4c6ba8e24b715a1c8ede8962dc5443fe061d7a)
+ get_cookie_uuid(), [0c9e06cb](https://github.com/mrjackwills/mealpedant_api/commit/0c9e06cbc7e6855fc2b33b029b911d3735cf7bc2)

# <a href='https://github.com/mrjackwills/mealpedant_api/releases/tag/v1.5.13'>v1.5.13</a>
### 2024-09-06

### Chores
+ Rust 1.81.0 linting, [cbca6a16](https://github.com/mrjackwills/mealpedant_api/commit/cbca6a1625dcefee51c9fb1cf7a434dffae71cae)
+ fred.rs turbofish, [d0c0acc0](https://github.com/mrjackwills/mealpedant_api/commit/d0c0acc008e491189df42a374c6c845f7bca9da0)
+ dependencies updated, [0cd6f8c1](https://github.com/mrjackwills/mealpedant_api/commit/0cd6f8c133815fb0f37b7c3ed055f1aa9945cdc0)

### Features
+ use `fs::exists`, [7e01f122](https://github.com/mrjackwills/mealpedant_api/commit/7e01f122ff8ad2b11d04b24f7609cb95e249cd7e), [cd9498c1](https://github.com/mrjackwills/mealpedant_api/commit/cd9498c17472945be0a6e4af105117dfa5bec41c)

### Refactors
+ healthchecks updated, [92c37bba](https://github.com/mrjackwills/mealpedant_api/commit/92c37bba2987f08ffb9653b9276e3838589264d5)

# <a href='https://github.com/mrjackwills/mealpedant_api/releases/tag/v1.5.12'>v1.5.12</a>
### 2024-08-14

### Chores
+ .devcontainer docker-in-docker, [b9d00496](https://github.com/mrjackwills/mealpedant_api/commit/b9d00496cbf5dd85c17bf09aafb5b3d5a30d7ac8)
+ dependencies updated, [3dd66ac7](https://github.com/mrjackwills/mealpedant_api/commit/3dd66ac7f42e6eea83352d53f92976aa70da7a22)

### Features
+ switch from `/dev/shm` to `/ramdrive`, [24e47958](https://github.com/mrjackwills/mealpedant_api/commit/24e47958c45cb8fc8516bcfd60c8f893e59718cf)

### Fixes
+ api healthcheck more robust and *correct*, [748c6a4f](https://github.com/mrjackwills/mealpedant_api/commit/748c6a4fe235db91c172bd27d067fe38055a4ae7)
+ run.sh directories location, [9f5a3810](https://github.com/mrjackwills/mealpedant_api/commit/9f5a3810b1775b55bf658c20431c56d447246264)
+ increase api Docker memory limits, [3fc61417](https://github.com/mrjackwills/mealpedant_api/commit/3fc61417663574ef29c0987b8b128cb21dc6b726)

### Refactors
+ replace OnceCell with std::sync::LazyLock, [40c41d9f](https://github.com/mrjackwills/mealpedant_api/commit/40c41d9f9fc7279ffe928aa203cae4b59ce9d12c)

# <a href='https://github.com/mrjackwills/mealpedant_api/releases/tag/v1.5.11'>v1.5.11</a>
### 2024-07-26

### Chores
+ .devcontainer updated, [e42eeacc](https://github.com/mrjackwills/mealpedant_api/commit/e42eeacc0c78b33daa5bdd6216a1c3ee744e156a)
+ dependencies updated, [8b4a3f38](https://github.com/mrjackwills/mealpedant_api/commit/8b4a3f38aa001b8bc1f6342b4e7eb1967359da6c)

### Fixes
+ connect to postgres with `new_without_pgpass()`, [2549de4f](https://github.com/mrjackwills/mealpedant_api/commit/2549de4f2a891f391f6a3e3ea2ade478e632287f)
+ Dockerfile command case, [a635bca0](https://github.com/mrjackwills/mealpedant_api/commit/a635bca07000029d6d1fbbaa649202b5d4dd2a04)

# <a href='https://github.com/mrjackwills/mealpedant_api/releases/tag/v1.5.10'>v1.5.10</a>
### 2024-06-17

### Chores
+ docker alpine bump, [d9a101a1](https://github.com/mrjackwills/mealpedant_api/commit/d9a101a1b868c4e7e85ad0d70c4b19b5f505c131)
+ dependencies updated, [fb116844](https://github.com/mrjackwills/mealpedant_api/commit/fb1168441cea120b32ae7641f5b3679ba3108750)
+ run.sh v0.3.0, [be61401b](https://github.com/mrjackwills/mealpedant_api/commit/be61401b5b7b70efdd308cce3166e5eac8b0f009)

### Refactors
+ dead code removed, [84270705](https://github.com/mrjackwills/mealpedant_api/commit/842707052c6ebfe924b32c6cea59d630b00c94cc)
+ sql file, [480467d8](https://github.com/mrjackwills/mealpedant_api/commit/480467d8ff4b31c63d2f1c73992eebc206cd9560)
+ replace OR operator with IN, [33078439](https://github.com/mrjackwills/mealpedant_api/commit/33078439a293e9b99dd11c46b3d67b0facd08763)

### Fixes
+ exit on tracing error, [1057ed06](https://github.com/mrjackwills/mealpedant_api/commit/1057ed0622156dd13e0e1a03ad23efa5440a0f7d)

# <a href='https://github.com/mrjackwills/mealpedant_api/releases/tag/v1.5.9'>v1.5.9</a>
### 2024-05-07

### Chores
+ dependencies updated, [d044e81c](https://github.com/mrjackwills/mealpedant_api/commit/d044e81c1ad49ebacf8a3446aef05883b38c4e04), [1ead873a](https://github.com/mrjackwills/mealpedant_api/commit/1ead873a866313df86e2a91900ebfa89bfd151b9)
+ Rust 1.78.0 linting, [350995b3](https://github.com/mrjackwills/mealpedant_api/commit/350995b3237887a2f19ff1e672adbe779118f84c)

### Features
+ use .d directory, [0779b78a](https://github.com/mrjackwills/mealpedant_api/commit/0779b78a58c391ab052943cdd6bad115d9ad8ea6)

# <a href='https://github.com/mrjackwills/mealpedant_api/releases/tag/v1.5.8'>v1.5.8</a>
### 2024-04-01

### Chores
+ dependencies updated, [6703ad59](https://github.com/mrjackwills/mealpedant_api/commit/6703ad592bebe22b67b8b9a1e716d449ac2237e3), [8bfab35d](https://github.com/mrjackwills/mealpedant_api/commit/8bfab35d8d81d0e78d1d880af392ada4a2fea79a)

### Features
+ use mimalloc, [10f6ec9e](https://github.com/mrjackwills/mealpedant_api/commit/10f6ec9ed48ebd25ff7285cbb9c2bed7bb3c0d41)
+ show name & version at start, [c6db0b4b](https://github.com/mrjackwills/mealpedant_api/commit/c6db0b4b37aedabf9bf89c52cf9007e414cd50de)

### Fixes
+ image encode function param color.into(), [f8c0e44b](https://github.com/mrjackwills/mealpedant_api/commit/f8c0e44b21f774cdd97891e3708e0c2b133401fd)
+ reduce api docker memory limit, [af160078](https://github.com/mrjackwills/mealpedant_api/commit/af16007846df64a6d5f990943ed131a4e25e14e6)

### Refactors
+ as ref clone fix, [53a07384](https://github.com/mrjackwills/mealpedant_api/commit/53a07384c5ef2f9b0a5f6210719502cc174509f8)
+ dead code removed, [9e18bcab](https://github.com/mrjackwills/mealpedant_api/commit/9e18bcabc843d099ba4da48c71620f7f759335b2)

### Tests
+ api_router_incognito_signin_post_valid_session, [4acfe265](https://github.com/mrjackwills/mealpedant_api/commit/4acfe265ae9888db819d42e9b64bac27e5581200)

# <a href='https://github.com/mrjackwills/mealpedant_api/releases/tag/v1.5.7'>v1.5.7</a>
### 2024-02-15

### Chores
+ create_release v0.5.5, [8ea10cb2](https://github.com/mrjackwills/mealpedant_api/commit/8ea10cb25d9def8e708a10bbe51a54f63cf49e46)

### Features
+ use redis hashes, [3c5cc115](https://github.com/mrjackwills/mealpedant_api/commit/3c5cc115dc1d1c094362a9ee7e98313690d6a163)

### Fixes
+ authentication when password invalid, [33857961](https://github.com/mrjackwills/mealpedant_api/commit/338579612107083213b5b20f4cbff1686a4ab638)

# <a href='https://github.com/mrjackwills/mealpedant_api/releases/tag/v1.5.6'>v1.5.6</a>
### 2024-02-10

### Chores
+ GitHub action improved, [60cb57b2](https://github.com/mrjackwills/mealpedant_api/commit/60cb57b2948762dd0b75e0bc1e67349f11c4f8d2)
+ run.sh updated, [c490a4b7](https://github.com/mrjackwills/mealpedant_api/commit/c490a4b745178ec975d397234245a58a6f3f13b0)
+ .devcontainer updated, [8b3f26f0](https://github.com/mrjackwills/mealpedant_api/commit/8b3f26f0f8daaa661c0339881a266f8d968169b6)
+ create_release.sh v0.5.3, [dbba4292](https://github.com/mrjackwills/mealpedant_api/commit/dbba4292b6f85861b35f1ae20e64799d24933632)
+ dependencies updated, [a277bdf4](https://github.com/mrjackwills/mealpedant_api/commit/a277bdf4c3a14e411a07e0de77f95924267c6f84)

### Features
+ replace redis with fred, [da96cad5](https://github.com/mrjackwills/mealpedant_api/commit/da96cad59ee6befb914c32acd4e6e5e406bcc048)

### Fixes
+ change Arc<Mutex<redis>> to ConnectionManager (now redundant), [d7ad94a3](https://github.com/mrjackwills/mealpedant_api/commit/d7ad94a3b53ff1d52915fa2756b70402bf35c856)
+ docker-compose api memory limit increased, [da787db6](https://github.com/mrjackwills/mealpedant_api/commit/da787db65d64841c3afe6bab1455a7bb38222004)
+ argon cfg debug, [4ad24be5](https://github.com/mrjackwills/mealpedant_api/commit/4ad24be544e28677623e3bc436d32f1297116948)

### Refactors
+ internal!() macro in api_error, [8cc4fc88](https://github.com/mrjackwills/mealpedant_api/commit/8cc4fc88fe6280d22f9c429bb444ea7b5408e45a)
+ Dockerfiles & setup simplified, [3875b6b1](https://github.com/mrjackwills/mealpedant_api/commit/3875b6b1f7c59473992743805923298bb854f17b)
+ use into_iter(), [06bf23ea](https://github.com/mrjackwills/mealpedant_api/commit/06bf23ea7d2cd1c84f81af06e5c2d287ec801f55)

### Tests
+ login with backup code refactored, missing tests added, [407097d0](https://github.com/mrjackwills/mealpedant_api/commit/407097d0fd87d59b75974ef4728f756a3a2c60f9)
+ test: uuid test added, [e2065717](https://github.com/mrjackwills/mealpedant_api/commit/e2065717f4983a05de51aaba4eba0f049b456b70)

# <a href='https://github.com/mrjackwills/mealpedant_api/releases/tag/v1.5.5'>v1.5.5</a>
### 2024-01-06

### Chores
+ dependencies updated, [088eef39](https://github.com/mrjackwills/mealpedant_api/commit/088eef39548b7dddea7d1b5ac2508ce4f8a04d5c)
+ Docker tz updated, [dc91f187](https://github.com/mrjackwills/mealpedant_api/commit/dc91f1876919e7dba91b4e9da76ed374776877ea)

### Refactors
+ dead code removed, [29ce9c70](https://github.com/mrjackwills/mealpedant_api/commit/29ce9c70b36146942dcbadc6815c7b8eb5224eba)

### Reverts
+ unit_strict, use ParamStruct, [db314c7e](https://github.com/mrjackwills/mealpedant_api/commit/db314c7ec19f8b63a5a4789c577fcd7f90c03d9e)

# <a href='https://github.com/mrjackwills/mealpedant_api/releases/tag/v1.5.4'>v1.5.4</a>
### 2024-01-05

### Chores
+ dependencies updated, [78ca6be7](https://github.com/mrjackwills/mealpedant_api/commit/78ca6be719a319e9137bcd5459571bdac6e4c271)

### Features
+ deserialize for unit structs for params, [4852a1c0](https://github.com/mrjackwills/mealpedant_api/commit/4852a1c00178ab6826a6fe144f7d602e0f5a609f)

### Fixes
+ session_set expire, [de4afd62](https://github.com/mrjackwills/mealpedant_api/commit/de4afd624713ef87953710ef78606119a22c2fc8)
+ .gitattributes, [97473ced](https://github.com/mrjackwills/mealpedant_api/commit/97473ced408a29875f95efa452e72f3675d63b3d)

# <a href='https://github.com/mrjackwills/mealpedant_api/releases/tag/v1.5.3'>v1.5.3</a>
### 2023-12-30

### Chores
+ Rust 1.75.0 linting, [d2a29ee9](https://github.com/mrjackwills/mealpedant_api/commit/d2a29ee94c838e513b14c8a9a46cce4f55b467f5)
+ dependencies updated, [58a9255f](https://github.com/mrjackwills/mealpedant_api/commit/58a9255f908c7a5a5fba7ff9ebd8e2aaa420f305)
+ Docker images alpine bump to 3.19, [0559ebbf](https://github.com/mrjackwills/mealpedant_api/commit/0559ebbf45bbe8ff2787841f4a1d24bf5d4da278)
+ .devcontainer updated, [68960fdb](https://github.com/mrjackwills/mealpedant_api/commit/68960fdb26195208f84325d96d540b34c87e6077)

### Features
+ run.sh v0.1.0, [08e47a96](https://github.com/mrjackwills/mealpedant_api/commit/08e47a9658b9e473957a28dea07e3f5453a872f4)
+ emailer & emalier template updated, [c1ad8e51](https://github.com/mrjackwills/mealpedant_api/commit/c1ad8e51496e0670cb2070676c93d99bcb4c0b37)

### Refactors
+ ttl rename, [d4236ab9](https://github.com/mrjackwills/mealpedant_api/commit/d4236ab964a07a29c5abc49f22479c1896815a54)

### Reverts
+ graceful shutdown reimplemented, [da5f37f1](https://github.com/mrjackwills/mealpedant_api/commit/da5f37f18322f9330150157b901ef196adcc6dcc)

# <a href='https://github.com/mrjackwills/mealpedant_api/releases/tag/v1.5.2'>v1.5.2</a>
### 2023-11-28

### Chores
+ axum upgraded to 0.7, [2a5413c7](https://github.com/mrjackwills/mealpedant_api/commit/2a5413c787cfb7d895afadebeca0d3865386ba50)

### Features
+ Use Arc for application state, [0aa755a9](https://github.com/mrjackwills/mealpedant_api/commit/0aa755a9329419829398384a6ca968f0862e46a3)

# <a href='https://github.com/mrjackwills/mealpedant_api/releases/tag/v1.5.1'>v1.5.1</a>
### 2023-11-17

### Chores
+ dependencies updated, [92154f9f](https://github.com/mrjackwills/mealpedant_api/commit/92154f9f254726f8cba1f871f545c1dfdda83f2b), [b937986f](https://github.com/mrjackwills/mealpedant_api/commit/b937986f3615fb5775f26191dc9273733e1e7899)
+ Rust 1.74.0 linting, [080166a8](https://github.com/mrjackwills/mealpedant_api/commit/080166a8a1843bcd4a42688fe5ccf8207681020a)
+ GitHub action updated, [b0ca4648](https://github.com/mrjackwills/mealpedant_api/commit/b0ca4648f71d3bb859fd3b42497cf9b50996b1ae)
+ .devcontainer updated, [075c8fa7](https://github.com/mrjackwills/mealpedant_api/commit/075c8fa758af13596949822da666222b4a75abad)
+ .gitattributes updated, [126ba671](https://github.com/mrjackwills/mealpedant_api/commit/126ba6718a601fe143b2d93693328c191eba2435)

### Fixes
+ banned domains postgres init, [14f54c03](https://github.com/mrjackwills/mealpedant_api/commit/14f54c03e4b33064918543d8b0f73de9bc0302d9)
+ Authentication> Authorization, [88327c13](https://github.com/mrjackwills/mealpedant_api/commit/88327c130e8ef81025ce12671bd67b3bb4dfb67f)
+ backup token authentication, [5a589c8d](https://github.com/mrjackwills/mealpedant_api/commit/5a589c8d815ff9db31d509e54d1cca34edcc0a55)

### Refactors
+ dead code removed, [57e371c3](https://github.com/mrjackwills/mealpedant_api/commit/57e371c345498c1ed0dde6f7ab5e3b4e391e42b6)

### Tests
+ banned email domain test update, [15336dfd](https://github.com/mrjackwills/mealpedant_api/commit/15336dfdf95d9c28595835045ed4d2f146a9eb13)

# <a href='https://github.com/mrjackwills/mealpedant_api/releases/tag/v1.5.0'>v1.5.0</a>
### 2023-10-06

### Chores
+ dependencies updated, [6ea1c028](https://github.com/mrjackwills/mealpedant_api/commit/6ea1c02857573fe96ac569e856ea2b1cf886e800)
+ postgres updated to 16, [49049e24](https://github.com/mrjackwills/mealpedant_api/commit/49049e24964123d38cfbca7da1655983d85738f4)
+ Rust 1.73.0 linting, [db734c7e](https://github.com/mrjackwills/mealpedant_api/commit/db734c7ebb020f66efd65ef07a2dcc792ab06351)

### Features
+ incoming json trimmed, [22645d7c](https://github.com/mrjackwills/mealpedant_api/commit/22645d7c368fac290187745dd835d8e1d1aac62e)

### Tests
+ Trimmed tests updated, [136d8316](https://github.com/mrjackwills/mealpedant_api/commit/136d83169a317527b0bb91c04b9e1db04591274e)

# <a href='https://github.com/mrjackwills/mealpedant_api/releases/tag/v1.4.3'>v1.4.3</a>
### 2023-08-25

### Chores
+ Rust 1.72.0 linting, [bdc0fa8d](https://github.com/mrjackwills/mealpedant_api/commit/bdc0fa8d49cdab26ac92ac736121233195576496)
+ dependencies updated, [816ea39f](https://github.com/mrjackwills/mealpedant_api/commit/816ea39f47c18abd15e7c4cd5c890799c06ed715)

# <a href='https://github.com/mrjackwills/mealpedant_api/releases/tag/v1.4.2'>v1.4.2</a>
### 2023-07-29

### Chores
+ dependencies updated, [7b41090c](https://github.com/mrjackwills/mealpedant_api/commit/7b41090cae2de6673e9bb557f258016200838d78)
+ create_release 0.3.0, [537a9fe1](https://github.com/mrjackwills/mealpedant_api/commit/537a9fe15b4b875f6396d516c665bf0e70e642e7)

### Features
+ define_routes!() macro, [8a3c37cd](https://github.com/mrjackwills/mealpedant_api/commit/8a3c37cdf2782bcbb97bae4bcc1ce6db5ca65935)

 # <a href='https://github.com/mrjackwills/mealpedant_api/releases/tag/v1.4.1'>v1.4.1</a>
### 2023-06-08


### Chores
+ dependencies updated, [919a988f](https://github.com/mrjackwills/mealpedant_api/commit/919a988f9dca02839a81db603dedbc03207bbae8), [5aff9bf0](https://github.com/mrjackwills/mealpedant_api/commit/5aff9bf085d3d633e4c27ded1ec529f88f8fc849)
+ Docker alpine bump to 3.18, [281da7a2](https://github.com/mrjackwills/mealpedant_api/commit/281da7a2fa9ba7c6d4408f2a9fcaa31de6e3030e)

### Features
+ `sleep!()` macro, [89baf679](https://github.com/mrjackwills/mealpedant_api/commit/89baf6797962f8b613d6e0cc2fa555fe794dddbd)
+ Cargo.toml lto thin, [0b2249eb](https://github.com/mrjackwills/mealpedant_api/commit/0b2249eb5fa3c035398262bdb88f2664cb367f6c)

### Fixes
+ get_prefix() removed, [3638c899](https://github.com/mrjackwills/mealpedant_api/commit/3638c8993cd88e64fcab44f0dc0bfa562d40be52)

### Reverts
+ .devcontainer sparse protocol now default, [5557a53b](https://github.com/mrjackwills/mealpedant_api/commit/5557a53bb74d0da6f1f80b5b0c6ffb8175be59d1)

# <a href='https://github.com/mrjackwills/mealpedant_api/releases/tag/v1.4.0'>v1.4.0</a>
### 2023-03-17

### Chores
+ devcontainer sparse protocol index, [ae6b36be](https://github.com/mrjackwills/mealpedant_api/commit/ae6b36be5e198684f236e606c4db730f79d89c61)
+ dependencies updated, [c8d550da](https://github.com/mrjackwills/mealpedant_api/commit/c8d550da59617679f74a99021f0b99255be7195b)
+ `base32` dev dependency removed, [e8fcb3f8](https://github.com/mrjackwills/mealpedant_api/commit/e8fcb3f8df8a81e61c662f0aa515f096c47ca80f)

### Features
+ use `totp-rs` for two factor auth, [7f35f1c0](https://github.com/mrjackwills/mealpedant_api/commit/7f35f1c03141d9f8bce1194b3d5f89fbe795eb66)
+ api.Dockerfile build from source, [4c2ef231](https://github.com/mrjackwills/mealpedant_api/commit/4c2ef2312999245f6f27e9391e5ab94f69ba50f0)

### Refactors
+ `SysInfo`, and use `tokio::fs`, [701bff73](https://github.com/mrjackwills/mealpedant_api/commit/701bff737d9ec656729d7ee62d672cb8f12ee45a), [ec3c9b29](https://github.com/mrjackwills/mealpedant_api/commit/ec3c9b291c49e0362a287ea1ab0f586e559d0e89)
+ use `unwrap_or`, [2aa6736c](https://github.com/mrjackwills/mealpedant_api/commit/2aa6736c371dd5fea7bae8481171aee91781a6cb)

### Tests
+ use `FLUSHDB` in tests, [d0071e38](https://github.com/mrjackwills/mealpedant_api/commit/d0071e3805809648ed0c804851d2447a9c4e1925)

# <a href='https://github.com/mrjackwills/mealpedant_api/releases/tag/v1.3.1'>v1.3.1</a>
### 2023-03-07

### Chores
+ Dockerfiles updated, [67601527](https://github.com/mrjackwills/mealpedant_api/commit/676015270958d969c4c50c83b486a040596a1392)
+ typos.toml add redis.conf, [ab466870](https://github.com/mrjackwills/mealpedant_api/commit/ab466870ed10a6acbd7928ab2f91ebdbee32a43a)

### Features
+ api dockerfile build from source, [b875b7a8](https://github.com/mrjackwills/mealpedant_api/commit/b875b7a8896f4d21ccd5c21105d5f7a560ed7bfc)
+ argon2, and associated methods, updated, [3a5837f6](https://github.com/mrjackwills/mealpedant_api/commit/3a5837f6cab19690ea514d172aa3b319dbe57a43)

### Fixes
+ create_release update, [3454e776](https://github.com/mrjackwills/mealpedant_api/commit/3454e776d890373624ce6fd1ce69d8901c0460df)
+ github action tag regex, [bf3ed841](https://github.com/mrjackwills/mealpedant_api/commit/bf3ed841505f72acfb21903be8c1350143e3c4b0)
+ serde_json downcast error fix, [2b360ade](https://github.com/mrjackwills/mealpedant_api/commit/2b360ade967a2639c3a291f26cf539eaec12aaa1)
+ api.Dockerfile missing gnupg dependency, [36c1aec4](https://github.com/mrjackwills/mealpedant_api/commit/36c1aec4fa5202d58b8c0bf3c13ce16a1cf93d4c)

### Refactors
+ postgreSQL queries use `USING(x)` where appropriate, [a6b76a16](https://github.com/mrjackwills/mealpedant_api/commit/a6b76a16f984a6ccef909d1624424161766e201e)

# <a href='https://github.com/mrjackwills/mealpedant_api/releases/tag/v1.3.0'>v1.3.0</a>
### 2023-02-11

### Chores
+ multiple typos, [1354e516](https://github.com/mrjackwills/mealpedant_api/commit/1354e516a485c0739bd705d4075678d81fd41556)
+ dev container updated, [4fd27b2e](https://github.com/mrjackwills/mealpedant_api/commit/4fd27b2e1c97e831cea38903afd0da1f64c6748c), [dccce72c](https://github.com/mrjackwills/mealpedant_api/commit/dccce72c9dd48e2c4685b5adcc129d45ec6792da)
+ dependencies updated, openssl removed, [7e256374](https://github.com/mrjackwills/mealpedant_api/commit/7e256374cdb6089c2c9fdfb97a58a7c83fbc4ba0)

### Features
+ use age for encryption, [35fca144](https://github.com/mrjackwills/mealpedant_api/commit/35fca1446b3d527a77b7d1365488d26c16c91c1f)
+ dev docker mount db's in ram, [dc1402ef](https://github.com/mrjackwills/mealpedant_api/commit/dc1402ef424f8cd2163c9b6dfb6d94315a42dd42)

### Refactors
+ Handle uuid parsing errors manually, [894f7231](https://github.com/mrjackwills/mealpedant_api/commit/894f723146a66b84464a02b4e63308259157764f)

# <a href='https://github.com/mrjackwills/mealpedant_api/releases/tag/v1.2.3'>v1.2.3</a>
### 2023-01-23

### Chores
+ dependencies updated, [9c765c1c](https://github.com/mrjackwills/mealpedant_api/commit/9c765c1cd26fcf32692024edecf72738d08e0610)

### Features
+ AppEnv use enum instead of bools, [72cff0cb](https://github.com/mrjackwills/mealpedant_api/commit/72cff0cb13b2df1a366f2b74af02ccf7aee88bc2)

### Fixes
+ add timeout to hibp request, [970bb193](https://github.com/mrjackwills/mealpedant_api/commit/970bb1933f357f673317b9fd5037e90f460ef16b)
+ ratelimit ttl isize, [3564d980](https://github.com/mrjackwills/mealpedant_api/commit/3564d980dba1acc6f348de1e9a8951e3fe3c43d0)

### Refactors
+ store log level in app_env directly, [f421cdc1](https://github.com/mrjackwills/mealpedant_api/commit/f421cdc1c2266c6f7fa1bb81eecc0f23826b905c)
+ authentication, [02b15aac](https://github.com/mrjackwills/mealpedant_api/commit/02b15aac332790e7f459fe35f7fddb322dc24d9d)

### Tests
+ two_fa_always required method, [794ecf9a](https://github.com/mrjackwills/mealpedant_api/commit/794ecf9adfd8f05694b7b9454dcba37f48d7d6d4)

# <a href='https://github.com/mrjackwills/mealpedant_api/releases/tag/v1.2.2'>v1.2.2</a>
### 2022-12-17

### Chores
+ dependencies updated, [1d8ca5fc](https://github.com/mrjackwills/mealpedant_api/commit/1d8ca5fc20f2b93accee7322637671224921fecc)

### Features
+ remove body size on photo post, [84e7062e](https://github.com/mrjackwills/mealpedant_api/commit/84e7062e30c4f33a6cf70b0dd3bb68b0e86f1722)

### Fixes
+ test_image.jpg increase size to > 3mb, [bb798523](https://github.com/mrjackwills/mealpedant_api/commit/bb7985239851c990e04e04d63543c4add00f15ab)
+ docker container(s) use ubuntu, [da07074a](https://github.com/mrjackwills/mealpedant_api/commit/da07074a80aa2c5872315654220727efc9cec2c7)

# <a href='https://github.com/mrjackwills/mealpedant_api/releases/tag/v1.2.1'>v1.2.1</a>
### 2022-12-15

### Chores
+ linting with Rust 1.66, [7d8a5542](https://github.com/mrjackwills/mealpedant_api/commit/7d8a554281593a02bfe219bd861ba4095c6f224e)
+ docker alpine bump, [5a754b86](https://github.com/mrjackwills/mealpedant_api/commit/5a754b86b467ddaeac54691cdacb408d778e26f8)
+ dependencies updated, [8c36a2d4](https://github.com/mrjackwills/mealpedant_api/commit/8c36a2d4127517dde4fb6b4c3a0c0b88b1c2bd72), [39522f36](https://github.com/mrjackwills/mealpedant_api/commit/39522f3667f3e807c0a56c39a6d05b297c2fcd56)

### Features
+ use tuple struct for Argonhash, [e6d161b8](https://github.com/mrjackwills/mealpedant_api/commit/e6d161b830336731520fa83bb18e801ad7cb925e)
+ github action workflow use rust cache, [c2d33297](https://github.com/mrjackwills/mealpedant_api/commit/c2d332970a3e66ad660dbf931311480b96b53cb1)

### Fixes
+ session ttl usize try_from, [d4916d15](https://github.com/mrjackwills/mealpedant_api/commit/d4916d15aaef4d2637b8197e355065369e12f866)
+ redundant cargo-watch install in devcontainer.json removed, [02880955](https://github.com/mrjackwills/mealpedant_api/commit/028809557fde88a9b540347d8811d786fa1dac86)

### Refactors
+ remove Deserialize from ModelMeal, [8cb580c9](https://github.com/mrjackwills/mealpedant_api/commit/8cb580c9b2f7928f65ec0761dd2e55229d1e25b2)
+ use cookiejar as param, rather than extracting from parts, [b177b9b2](https://github.com/mrjackwills/mealpedant_api/commit/b177b9b2599facbb4d11e558a2c83726184ada8a)


# <a href='https://github.com/mrjackwills/mealpedant_api/releases/tag/v1.2.0'>v1.2.0</a>
### 2022-11-26

### Chores
+ aggressive linting with rust 1.65.0, [94f84080](https://github.com/mrjackwills/mealpedant_api/commit/94f840801138eb8d7b8a2f35a2e4241fed4c7d4f)
+ dependencies updated, [5a8d4a53](https://github.com/mrjackwills/mealpedant_api/commit/5a8d4a53e9fdc02c6ffbdae09d84a4bca10f722e)
+ create_release v0.1.2, [c7718421](https://github.com/mrjackwills/mealpedant_api/commit/c7718421106861779323c4b10c4d6302be508b7f)
+ dotenv > dotenvy, uuid upgraded, [9e74681c](https://github.com/mrjackwills/mealpedant_api/commit/9e74681c9baf2fb7801b3c746944e527800a7f98)

### Docs
+ readme, [4002fd73](https://github.com/mrjackwills/mealpedant_api/commit/4002fd73c33d0f95b7a4015e72af4e729cd3757d)

### Features
+ replace lazy_static with once_cell, [26305f55](https://github.com/mrjackwills/mealpedant_api/commit/26305f55a85eae7b6adcfa72ae854545e680d459)
+ update axum to 0.6, [40d5d0c4](https://github.com/mrjackwills/mealpedant_api/commit/40d5d0c4501e9437381a0df5422d236102d3555a)
+ upgrade postgres to 15, [d7ffd017](https://github.com/mrjackwills/mealpedant_api/commit/d7ffd017a012c649771a7471b664512a371b3060)
+ use dtolnay/rust-toolchain in github workflow, [8f1182b6](https://github.com/mrjackwills/mealpedant_api/commit/8f1182b60233499249f8a74f0cd8fb559219f6e1)

### Fixes
+ track Cargo.lock, [be606910](https://github.com/mrjackwills/mealpedant_api/commit/be6069108e8df99eebda409658350871772e8bed)
+ rate limiter fix, [b250b12e](https://github.com/mrjackwills/mealpedant_api/commit/b250b12ea101283a42318a1c7805eb71ed6eb63e)
+ photo name filename parse fix, [6b2429aa](https://github.com/mrjackwills/mealpedant_api/commit/6b2429aa7fc2225e509c384db5f2aac3dd8d9f0d)

### Refactors
+ map_or_else to map_or, [b0b3755e](https://github.com/mrjackwills/mealpedant_api/commit/b0b3755ef15f84224615df4ce73d4ede777dd3d6)
+ get_addr into own function, [925641da](https://github.com/mrjackwills/mealpedant_api/commit/925641daa1d3082aae0dc6dcd1e455de5933f309)
+ ratelimiter fix, [cd7b7554](https://github.com/mrjackwills/mealpedant_api/commit/cd7b7554a8c99cb593030134552f6ee11aff9fb3)

# <a href='https://github.com/mrjackwills/mealpedant_api/releases/tag/v1.1.0'>v1.1.0</a>
### 2022-09-13

### Chores
+ Update dependencies, removed anyhow, [98051e71](https://github.com/mrjackwills/mealpedant_api/commit/98051e71a293b44b87ee02df8e3e4a409151e50b),

### Features
+ Store data in redis using redis hashes, [facbe98e](https://github.com/mrjackwills/mealpedant_api/commit/facbe98e4c9dd2d6c6ba0ea2f157584cc070029d),

# <a href='https://github.com/mrjackwills/mealpedant_api/releases/tag/v1.0.3'>v1.0.3</a>
### 2022-08-12

### Chores
+ aggressive linting, [43214fea](https://github.com/mrjackwills/mealpedant_api/commit/43214fea2160dc63689b7203efc5dacd37a25705),
+ dependency removed, [cd877118](https://github.com/mrjackwills/mealpedant_api/commit/cd8771186b60bdb1eb35ace6430cd5772707230a),
+ dev dockerfile updated, [b0f8c60a](https://github.com/mrjackwills/mealpedant_api/commit/b0f8c60ae04bf7477f45b08ffd92bc9a0cd3f6e0),
+ dependencies updated, [ebc45a15](https://github.com/mrjackwills/mealpedant_api/commit/ebc45a15786ff98c01b339b55b0b0d9b064216a3),

### Docs
+ Readme.md tweak, [12b7ecdc](https://github.com/mrjackwills/mealpedant_api/commit/12b7ecdc81158caeb7f5a7b71001430c99b03d5c),

### Features
+ Logs written to disk as JSON, parsed & sent as JSON to frontend, [6357a2d3](https://github.com/mrjackwills/mealpedant_api/commit/6357a2d34ebfb3b36e59be5c6d8e861e5ae6b472),
+ Switch api.Dockerfile from Alpine to Debian bullseye, [c0ed43b2](https://github.com/mrjackwills/mealpedant_api/commit/c0ed43b2a706d291a2b299f01f51f3f52732ac75),



# <a href='https://github.com/mrjackwills/mealpedant_api/releases/tag/v1.0.2'>v1.0.2</a>
### 2022-08-03

### Chores
+ dependencies updates, [b44222db](https://github.com/mrjackwills/mealpedant_api/commit/b44222dbc704262dfdfe6883e40057b14ad6b162),
+ dev docker context changed, [53287f6c](https://github.com/mrjackwills/mealpedant_api/commit/53287f6cb1d6c3192fdba2d8c0a58947e657b0aa),, [efd0a745](https://github.com/mrjackwills/mealpedant_api/commit/efd0a7452b008427c2dfdfdfb9ad1a87d90ec29c),
+ linting rule - clippy::unwrap_used, [587e7a5a](https://github.com/mrjackwills/mealpedant_api/commit/587e7a5a839aa90b0b0fcfa18e552c253885d47d),, [a40d92da](https://github.com/mrjackwills/mealpedant_api/commit/a40d92da12150b5cfae261f1a3fe80f0ec08cf8c),
+ nursery linting, [a450e694](https://github.com/mrjackwills/mealpedant_api/commit/a450e6949870fe5c5be41cff7611a86432043428),
+ pedantic linting, [a77f9bb3](https://github.com/mrjackwills/mealpedant_api/commit/a77f9bb31dab4a57226710da20ce799dfd2f1a6c),

### Docs
+ readme typos, [fe7784ac](https://github.com/mrjackwills/mealpedant_api/commit/fe7784aca5ea3e61aeeb2ae68cc96a524e255e70),
+ Licence added, [d3a59f7c](https://github.com/mrjackwills/mealpedant_api/commit/d3a59f7c02806b3c9e9de6f039c961ce34a86d94),

### Features
+ create_release.sh build for production, [31f0962b](https://github.com/mrjackwills/mealpedant_api/commit/31f0962b10e5c14ef68caef7a995c387823706cc),

### Fixes
+ authenticate split into signing & password+token, [e392ff80](https://github.com/mrjackwills/mealpedant_api/commit/e392ff80d44931ae72ca25af04375800df5057da),


# <a href='https://github.com/mrjackwills/mealpedant_api/releases/tag/v1.0.1'>v1.0.1</a>
### 2022-07-20

### Fixes
+ Order list of backup files by date, [4ff7afdd](https://github.com/mrjackwills/mealpedant_api/commit/4ff7afdd9f880524a1c41f7f1d6577949c47c3ce),
+ use env to build redis.conf, [c2a6d286](https://github.com/mrjackwills/mealpedant_api/commit/c2a6d286bbf033117e4d7352f8ae9ed5b4faffab),
+ create_release auto update readme.md hyperlink, [8d28a0c4](https://github.com/mrjackwills/mealpedant_api/commit/8d28a0c419efa01f1e7c4d456eb571cd2e94ddea),
+ docker-compose, bind to exact .env file, [31c22280](https://github.com/mrjackwills/mealpedant_api/commit/31c22280d19cb78baba3e15a6cb614e61b3f3c92),
+ docker sql.init updated, [20695638](https://github.com/mrjackwills/mealpedant_api/commit/20695638141b371a41e936ef43bf168417dc6d98),

# <a href='https://github.com/mrjackwills/mealpedant_api/releases/tag/v1.0.0'>v1.0.0</a>
### 2022-07-19

### Features
+ init release
