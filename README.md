# locallibrary-plugin-ipod

A [locallibrary](https://github.com/cutenode/localnetwork/tree/main/apps/locallibrary) plugin that reads the songs, tags, ratings and playlists on a click-wheel iPod, so you can build a drive from them. It only reads: it never writes to the iPod.

It's a third-party plugin, so it isn't built into locallibrary and nobody from Local Network has reviewed it.

## What it reads

```sh
locallibrary collection export /Volumes/STICK --from ipod:itunesdb --folder /Volumes/IPOD --dry-run
```

A click-wheel iPod in disk mode is a drive. Its songs are in `iPod_Control/Music/F00` to `F49` under scrambled names, and `iPod_Control/iTunes/iTunesDB` says which song each file is. The plugin's `itunesdb` source reads that database: each song's title, artist, album, album artist, genre, composer, comment, year, star rating and BPM (when iTunes had one), and the playlists in their order. The master playlist (every song, named after the iPod) and empty playlists aren't built, and a second playlist of the same name gets a number after it. Smart playlists hold the songs iTunes chose when it last synced. Videos are left out, and so is a song whose file the database doesn't name. Each is counted among the plan's warnings.

The iPod is found from the folder chosen: the iPod itself, or a folder on it (`--folder /Volumes/IPOD/iPod_Control/Music`). `--option ipod=PATH` names it. A database iTunes rewrites while the build reads it (a sync) is refused: build again. It reads the iTunesDB of iPods up to the iPod classic, not the compressed iTunesCDB of later nanos.

The build copies the songs to the drive it writes, which can't be the iPod itself. An iPod has room for a rekordbox export of other music beside its own: Apple's firmware reads only `iPod_Control/`, and players only `PIONEER/` and `Contents/`.

## Run it now

You need locallibrary built from localnetwork's `main` ([its Install](https://github.com/cutenode/localnetwork/tree/main/apps/locallibrary#install)). Get the plugin's manifest and the program for your computer from the [latest release](https://github.com/cutenode/locallibrary-plugin-ipod/releases/latest). On a Mac with Apple silicon:

```sh
curl -LO https://github.com/cutenode/locallibrary-plugin-ipod/releases/latest/download/locallibrary-plugin.json
curl -LO https://github.com/cutenode/locallibrary-plugin-ipod/releases/latest/download/locallibrary-plugin-ipod-aarch64-apple-darwin
chmod +x locallibrary-plugin-ipod-aarch64-apple-darwin
```

On Linux the program is `locallibrary-plugin-ipod-x86_64-unknown-linux-gnu`, and on Windows `locallibrary-plugin-ipod-x86_64-pc-windows-msvc.exe`. Or build it yourself with `cargo build --release`, which leaves it at `target/release/locallibrary-plugin-ipod`.

Check your locallibrary runs it, then give it to the command you run with `--dev-plugin MANIFEST:PROGRAM` (`;` between the two on Windows):

```sh
locallibrary plugin try locallibrary-plugin.json locallibrary-plugin-ipod-aarch64-apple-darwin
locallibrary --dev-plugin locallibrary-plugin.json:locallibrary-plugin-ipod-aarch64-apple-darwin \
  collection export /Volumes/STICK --from ipod:itunesdb --folder /Volumes/IPOD --dry-run
```

Nothing is installed: `--dev-plugin` loads it for that run only, and every run says so. To have it in every command and in the player, set `LOCALLIBRARY_DEV_PLUGINS` to the same `MANIFEST:PROGRAM`, with full paths. More in locallibrary's [plugin docs](https://github.com/cutenode/localnetwork/blob/main/apps/locallibrary/docs/plugins.md#writing-one).

## Install

Once a release has its Atmosphere records, its notes have the link. Install it with:

```sh
locallibrary plugin install at://ACCOUNT/software.release.version/KEY
```

locallibrary shows what the plugin asks for and installs it once you agree. `locallibrary plugin remove ipod` takes it away. More in locallibrary's [plugin docs](https://github.com/cutenode/localnetwork/blob/main/apps/locallibrary/docs/plugins.md#installing-one).

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for the checks every change passes and how to run them.

## License

[MIT](LICENSE)

iPod and iTunes are trademarks of Apple Inc., registered in the U.S. and other countries. This plugin isn't affiliated with or endorsed by Apple.
