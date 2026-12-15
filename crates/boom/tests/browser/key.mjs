// A program in the place of `ssh-keygen -Y sign -n <namespace> -f <key>`,
// for the browser's test of the page's forms (`page::the_forms_in_a_browser`,
// forms.spec.cjs), run by bun. It signs the act on its standard input with
// the test's soft security key, `sk-ssh-ed25519@openssh.com`, as an
// authenticator does with its person present, once the test touches the
// key; until then it waits, as a key waits for its touch. Beside the key:
//
// - `<key>.pub`, its public half, and `<key>.seed`, its secret, which the
//   test writes;
// - `<key>.touch`, which the test writes to touch the key, and this
//   program removes once it has signed;
// - `<key>.unplugged`, which the test writes for a key that is not
//   plugged in: this program then fails as `ssh-keygen` does;
// - `<key>.signing` and `<key>.helper`, the process ids of this program
//   and of the program that it starts, as `ssh-keygen` starts
//   `ssh-sk-helper`, which the test reads to see that the page ended both.
import { spawn } from "node:child_process";
import { createHash, createPrivateKey, sign } from "node:crypto";
import { existsSync, readFileSync, rmSync, writeFileSync } from "node:fs";

const args = process.argv.slice(2);
const after = (flag) => args[args.indexOf(flag) + 1];
const namespace = after("-n");
const key = after("-f");
if (args[0] !== "-Y" || args[1] !== "sign" || !namespace || !key) {
  process.stderr.write(`key.mjs signs alone: ${args.join(" ")}\n`);
  process.exit(1);
}
const act = Buffer.from(await Bun.stdin.arrayBuffer());

if (existsSync(`${key}.unplugged`)) {
  process.stderr.write("Couldn't sign message: device not found\n");
  process.exit(255);
}

writeFileSync(`${key}.signing`, String(process.pid));
const helper = spawn("sleep", ["600"], { stdio: "ignore" });
writeFileSync(`${key}.helper`, String(helper.pid));
process.stderr.write("Confirm user presence for key ED25519-SK\n");
while (!existsSync(`${key}.touch`)) {
  await Bun.sleep(20);
}
rmSync(`${key}.touch`, { force: true });
helper.kill();

// SSH's wire forms: a string is its length then its bytes.
const u32 = (n) => {
  const bytes = Buffer.alloc(4);
  bytes.writeUInt32BE(n);
  return bytes;
};
const string = (bytes) => Buffer.concat([u32(bytes.length), Buffer.from(bytes)]);
const sha = (name, bytes) => createHash(name).update(bytes).digest();

// The public key's blob, and the application that it names after its
// type and its 32 bytes.
const blob = Buffer.from(readFileSync(`${key}.pub`, "utf8").trim().split(/\s+/)[1], "base64");
const read = (at) => {
  const length = blob.readUInt32BE(at);
  return [blob.subarray(at + 4, at + 4 + length), at + 4 + length];
};
const [, afterType] = read(0);
const [, afterKey] = read(afterType);
const [application] = read(afterKey);

// The secret as PKCS #8, the prefix of an Ed25519 key's DER then its seed.
const seed = Buffer.from(readFileSync(`${key}.seed`, "utf8").trim(), "hex");
const secret = createPrivateKey({
  key: Buffer.concat([Buffer.from("302e020100300506032b657004220420", "hex"), seed]),
  format: "der",
  type: "pkcs8",
});

const HASH = "sha512";
const signed = Buffer.concat([
  Buffer.from("SSHSIG"),
  string(Buffer.from(namespace)),
  string(Buffer.alloc(0)),
  string(Buffer.from(HASH)),
  string(sha(HASH, act)),
]);
// What an authenticator signs: the application's hash, the flags, the
// counter and the hash of the signed data.
const PRESENT = 0x01;
const counter = u32(1);
const data = Buffer.concat([
  sha("sha256", application),
  Buffer.from([PRESENT]),
  counter,
  sha("sha256", signed),
]);
const signature = Buffer.concat([
  string(Buffer.from("sk-ssh-ed25519@openssh.com")),
  string(sign(null, data, secret)),
  Buffer.from([PRESENT]),
  counter,
]);
const sshsig = Buffer.concat([
  Buffer.from("SSHSIG"),
  u32(1),
  string(blob),
  string(Buffer.from(namespace)),
  string(Buffer.alloc(0)),
  string(Buffer.from(HASH)),
  string(signature),
]);
const lines = sshsig.toString("base64").match(/.{1,70}/g);
process.stdout.write(
  `-----BEGIN SSH SIGNATURE-----\n${lines.join("\n")}\n-----END SSH SIGNATURE-----\n`,
);
