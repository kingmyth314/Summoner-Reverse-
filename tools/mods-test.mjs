// Test mods for [Mods] (round 20, 2026-12-26; src/rust/notes/r20-mods.md), made from the game files of a test folder and written only into its mods\ folder.
// Holds no game data itself; never commit what it makes. The mods show which file the game used: red streets, other words in a question, other sounds.
// usage: node tools/mods-test.mjs good|broken|all --game DIR     makes the mods (every file of theirs is written anew, nothing is deleted)
//        node tools/mods-test.mjs pack OUT.vpp FILE...            makes a .vpp of files (also of use to people who make mods)
import { readFileSync, writeFileSync, mkdirSync, openSync, readSync, closeSync } from "node:fs";
import { join, dirname, basename, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { readDirectory } from "./vpp.mjs";

const SECTOR = 0x800;

/** A .vpp of [name, Buffer] pairs: a header sector, 64-byte entries, then each file at the next sector (docs/sum-exe/vsdk-packfile.md). */
export function makeVpp(files) {
  const up = (n) => Math.ceil(n / SECTOR) * SECTOR;
  const dir = Buffer.alloc(up(files.length * 64));
  files.forEach(([name, data], i) => {
    if (!/^[\w.()' &,!-]{1,59}$/.test(name)) throw new Error(`"${name}" is no name for a file in a .vpp`);
    dir.write(name, i * 64, "latin1");
    dir.writeUInt32LE(data.length, i * 64 + 60);
  });
  const parts = [Buffer.alloc(SECTOR), dir];
  for (const [, data] of files) parts.push(data, Buffer.alloc(up(data.length) - data.length));
  const all = Buffer.concat(parts);
  [0x51890ace, 1, files.length, all.length].forEach((v, i) => all.writeUInt32LE(v, i * 4));
  return all;
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) main(process.argv.slice(2));

function main(args) {
  const [cmd, ...rest] = args;
  if (cmd === "pack" && rest.length > 1) {
    writeFileSync(rest[0], makeVpp(rest.slice(1).map((f) => [basename(f), readFileSync(f)])));
    return console.log(`${rest[0]}: ${rest.length - 1} files`);
  }
  const game = rest[rest.indexOf("--game") + 1];
  if (!["good", "broken", "all"].includes(cmd) || !rest.includes("--game") || !game) {
    console.error("usage: node tools/mods-test.mjs good|broken|all --game DIR\n       node tools/mods-test.mjs pack OUT.vpp FILE...");
    process.exit(2);
  }
  const put = (rel, data) => {
    const p = join(game, "mods", rel);
    mkdirSync(dirname(p), { recursive: true });
    writeFileSync(p, data);
  };
  const about = (mod, name, text) => put(`${mod}/mod.txt`, `name = ${name}\r\nauthor = tools/mods-test.mjs\r\nversion = 1\r\ntext = ${text}\r\n`);
  const get = (vpp, name) => {
    const f = readDirectory(join(game, vpp)).files.find((x) => x.name.toLowerCase() === name.toLowerCase());
    if (!f) throw new Error(`${vpp} has no ${name}`);
    const b = Buffer.alloc(f.size), fd = openSync(join(game, vpp), "r");
    readSync(fd, b, 0, f.size, f.offset);
    closeSync(fd);
    return b;
  };
  const text = (vpp, name, edit) => {
    const old = get(vpp, name).toString("latin1"), now = edit(old);
    if (old === now) throw new Error(`${name}: nothing changed`);
    return Buffer.from(now, "latin1");
  };
  if (cmd !== "broken") good();
  if (cmd !== "good") broken();

  function good() {
    about("t-text", "Other words", "A loose text file: the question after Quit in the game's menu.");
    const quitGame = (t, w) => t.replace(/^(681,\s*\{)Quit game\}/m, `$1${w}}`);
    put("t-text/strings.tbl", text("tables.vpp", "strings.tbl", (t) => quitGame(t, "Words of t-text")));
    about("t-text2", "Still other words", "The same file, but in an archive, to try the order.");
    put("t-text2/words.vpp", makeVpp([["strings.tbl", text("tables.vpp", "strings.tbl", (t) => quitGame(t, "Words of t-text2"))]]));

    about("t-table", "Dear gold", "items.tbl with every value times ten, in an archive.");
    put("t-table/tables/t.vpp", makeVpp([["Items.tbl", text("tables.vpp", "items.tbl", (t) => t.replace(/^(\$Value:\s*)(\d+)/gm, (_, a, n) => a + n * 10))]]));

    // items.tbl is full (521 of 521): a new item takes the place of one that single player never uses. Every language has its own list.
    const items = (edit) => text("tables.vpp", "items.tbl", (t) => t.split(/^(?=#\w+\r?\n#Items)/m).map((s) => {
      const list = s.split(/^(?=\$Name:)/m);
      return list.length > 1 ? edit(list) : s;
    }).join(""));
    const named = (l, n) => l.find((x) => x.startsWith("$Name:") && x.split("\n")[0].includes(`"${n}"`));
    about("t-item", "One new item", "A sword in the place of the Tome of Masad, which only multiplayer has.");
    put("t-item/items.tbl", items((l) => l.map((x) => (x === named(l, "Tome of Masad") ? named(l, "Short Sword").replace("Short Sword", "Mod Sword") : x)).join("")));
    put("t-item/item_names.tbl", text("tables.vpp", "item_names.tbl", (t) => t.replace(/^3,\s*".*"/gm, '3,\t"Mod Sword"')));
    about("t-fewer", "One item fewer", "The Book of Masad taken out: every later item has another place in the list.");
    put("t-fewer/items.tbl", items((l) => l.filter((x) => x !== named(l, "Book of Masad")).join("")));
    put("t-fewer/item_names.tbl", text("tables.vpp", "item_names.tbl", (t) => t.replace(/^1,.*\r?\n/gm, "").replace(/^(\d+)(,\s*")/gm, (a, n, b) => (n > 1 ? n - 1 : n) + b)));

    about("t-script", "Other place", "The marketplace's level script: Joseph arrives 1.5 to the side.");
    put("t-script/lenele1aa_script.tbl", text("tables.vpp", "lenele1aa_script.tbl", (t) => t.replace("< -271.45, 0.02, 66.79 >", "< -272.95, 0.02, 66.79 >")));

    // every picture of the town's streets and walls, without green and blue
    about("t-texture", "Red streets", "Pictures in an archive.");
    const streets = readDirectory(join(game, "levelt.vpp")).files.filter((f) => /^lenele-.*\.tga$/i.test(f.name)).map((f) => [f.name, red(get("levelt.vpp", f.name))]);
    put("t-texture/textures.vpp", makeVpp(streets));

    about("t-sound", "Other steps", "One sound in the place of another.");
    put("t-sound/sounds/bkgl-walk.wav", get("sounds.vpp", "blacksmith01.wav"));
    // a path of more than 128 letters: Windows' own reader of sounds has old limits
    about("t-long", "Long path", "The same sound at the end of a long path.");
    put(`t-long/${"a folder with a long name/".repeat(5)}bkgl-walk.wav`, get("sounds.vpp", "blacksmith01.wav"));
    about("t-music", "Other music", "The marketplace with the music of a fight, in an archive.");
    put("t-music/m.vpp", makeVpp([["Lenele (Marketplace).wav", get("music.vpp", "01-boss-titus.wav")]]));
    about("t-movie", "Other movie", "One intro movie in the place of another.");
    put("t-movie/vlogo.bik", readFileSync(join(game, "data/movies/eaxlogo.bik")));

    // the level file with one texture's name changed to another of the same length: the streets' second stone everywhere
    about("t-level", "Other ground", "The marketplace's level file, loose.");
    const s3d = get("levelm.vpp", "lenele1aa.S3D");
    let n = 0;
    for (let i = 0; (i = s3d.indexOf("lenele-cobblestone01.tga", i, "latin1")) >= 0; i += 24, n++) s3d.write("lenele-cobblestone03.tga", i, "latin1");
    if (!n) throw new Error("lenele1aa.S3D: texture name not found");
    put("t-level/levels/lenele1aa.S3D", s3d);
    console.log(`good mods: 12 (t-texture ${streets.length} pictures, t-level ${n} names)`);
  }

  function broken() {
    const vpp = makeVpp([["strings.tbl", Buffer.alloc(5000, 32)], ["items.tbl", Buffer.alloc(100, 32)]]);
    const changed = (at, b) => { const v = Buffer.from(vpp); Buffer.from(b).copy(v, at); return v; };
    put("b-cut/a.vpp", vpp.subarray(0, vpp.length - 3000));
    put("b-header/a.vpp", changed(0, "RIFF"));
    put("b-past/a.vpp", changed(SECTOR + 60, [0, 0, 0, 0x40]));
    put("b-count/a.vpp", changed(8, [0xff, 0xff, 0xff, 0x7f]));
    put("b-out/a.vpp", changed(SECTOR, "..\\..\\strings.tbl\0"));
    put("b-drive/a.vpp", changed(SECTOR, "C:\\x.tbl\0"));
    put("b-device/a.vpp", changed(SECTOR, "nul.tbl\0"));
    put("b-zero/strings.tbl", "");
    put("b-odd/stra\u00dfe.tbl", "x");
    put("b-program/mod.dll", "x");
    // nothing wrong with the file, everything with what is in it: the game itself stops at it
    put("b-nonsense/items.tbl", "#Items\r\n$Name: \"Gold\"\r\n$Type: nonsense\r\n");
    mkdirSync(join(game, "mods/b-empty"), { recursive: true });
    console.log("broken mods: 12");
  }

  /** A .tga without green and blue: its colours, or its palette's. */
  function red(b) {
    b = Buffer.from(b);
    const palette = b[1] === 1, bits = palette ? b[7] : b[16], start = 18 + b[0];
    const count = palette ? b.readUInt16LE(5) : b.readUInt16LE(12) * b.readUInt16LE(14);
    if (b[2] > 3 || ![16, 24, 32].includes(bits)) throw new Error(`a .tga of type ${b[2]} with ${bits} bits`);
    for (let i = 0, at = start; i < count; i++, at += bits / 8) {
      if (bits === 16) b.writeUInt16LE(b.readUInt16LE(at) & 0xfc00, at);
      else b[at] = b[at + 1] = 0;
    }
    return b;
  }
}
