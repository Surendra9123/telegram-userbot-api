# grammers

Three parts of [grammers](https://codeberg.org/Lonami/grammers) by Lonami, the Telegram library for Rust, as of commit `b2840bdc1db78047a874ea9dab8996b566097bc4`:

* `grammers-tl-types`: the messages of Telegram's protocol as Rust types
* `grammers-tl-gen`: writes these types from the list
* `grammers-tl-parser`: reads the list

They are kept here so that the program can be built when the website of grammers cannot be reached.

The code is unchanged, with one exception: `grammers-tl-types/build.rs` reads the list of Telegram's types from `source/schema/api.tl`, so it exists only once. The tests of the three parts are left out.

grammers is licensed under MIT or Apache 2.0, at your choice. It is used here under the MIT licence, see [LICENSE-MIT](LICENSE-MIT).
