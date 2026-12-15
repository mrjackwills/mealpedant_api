### 2026-12-15

### Chores
+ .devcontainer updated, [d5b5a9282f7a8f83fce1853bbc31b040c3986460]
+ cargo fmt, [0342deab86d897402d6489c26bcedb16f8a2481d]
+ dependencies updated, [eae2979b64b795b8053afea8394954a7bd34d5f5]
+ Rust version bump, [baed2f6ea9364d6f5750913de302788d77bbf587]
+ upgrade to PostgreSQL 19, [f62a3adbee4c0bc8719ed90c15e969ab4a4dbac6]
+ workflow updated, [1ab682ae5ca1361cab6eed192b5a632da3cd8e1d]

### Features
+ add TTL to ip useragent cache, [1f74317fa262fa9878a26e66c69b9bc572b76bdd]
+ Dave photos private header, [99f520556e4c78308dff5ec79e3c967fea42702d]
+ postgres Docker alpine bump, [d31fe147b108dd240030ffe57c51e3e2f32e7499]
+ random sleep on invalid login, [bb62d64934437805f8f13173160c5f54ba876968]
+ refactor person aspect of meal query, [5d11ef1d4d611e51d8a0cc940d6efaf1fad70137]
+ upgrade to postgres 19, [a219e42e9caca6aff6a1700f0845c524752a82c9]

### Fixes
+ admin reset password, [da49de27d9e5e1be11c013e80990e9286c549c07]
+ clean up partial photo saves, [31e36f245c17f58fc1c7dbf0036a878e767cdaea]
+ cookie Domain parsing, [5fe08906b7fe20e557610822e5766898c9ab3f1a]
+ cookie stripping, [7469ce3af040435e5765f2b471e346ce965e68bb]
+ date deserialize only allow hyphens & no dates in the future, [bda4efbce734ff992739f8c26fd6eed7b814a6a5]
+ init_db errors, [a4247b754a19bfd87c909f71dddf99bb603f6b43]
+ invalid login query logic when no 2fa, [94f6e1310a9e4aa9a2ba00ec0ad32fbb017a59a3]
+ ipv6 ratelimit fix, [4b1ba7ac1f7fc23207cd71cb05108f9aaac4a692]
+ model_meal query!, [e9598ed37a7181b3e5e37eb62f87d619c8366ed8]
+ password reset logic, [07f1ab0816d86144e6c6b03de8aec099f39dcbcd], [f23280b7b7ce083a51ed5402f29eca6142146f32]
+ patchmeal person overwrite, [9f4d517c9a00297e07eef514927b590674ba1c91]
+ photoname deserializing, [1eac8353e52d857d483b567f9c3b1bed84e5a56c]
+ registration don't allow email is password, [9e25bea70c7529476f06df98878b41ba55055bbd]
+ remove duplicate meal response struct, [02ad9ab2ef71610ff935a1c0fdebfc9fb42e9bd1]
+ secure temporary pgpass handling for pg_dump, [0131d7fee3146e36fa660ae9fcca5dd1bd74f224]
+ use InvalidValue for Person From error, [fcd0746c89cd2287614085cc9cc94c008b304e33]
+ use NotFound instead of InvalidValue for meal base_patch, [36cd3a265f7fcddafda11f95f90364dd69b592f9]
+ validate meal photo pairs and trimmed string length, [0d178f82a638f033bd275f537ac3c3b90b76e630]
+ watermark location saturating sub, [e932530870adb8d0c98abbca3651bc3fe234d23b]
+ dangling photo on meal delete, [805f4bfb8552a8c402321bdd07ce17a45aeb3412]

### Refactors
+ Admin AllUsers query, [66f595fbb57baa9b5111fafbbfa6a52f522e5319]
+ model_food get_all use Hashmap Rather than vec.iter(), [ba80925e8322ff63814138b2760ee561af1e69cc]
+ Redis docker setup, [eb83b4dbaab33d46afbcc64b8c6c9bd51de1c9c1]

### Tests
+ api_router_admin_session_param_get_session, [8732d17cab1743c97c4db7a312ab0813579331bd]

see <a href='https://github.com/mrjackwills/mealpedant_api/blob/main/CHANGELOG.md'>CHANGELOG.md</a> for more details
