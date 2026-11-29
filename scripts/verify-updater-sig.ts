// Verifies Tauri updater signatures (minisign, prehashed Ed25519) against the
// pubkey in tauri.conf.json, the same check the installed app runs.
//   node scripts/verify-updater-sig.ts <artifact> [<artifact> ...]   (reads <artifact>.sig)
import { readFileSync } from 'fs';
import { createHash, createPublicKey, verify } from 'crypto';

const lines = (b64: string) => Buffer.from(b64.trim(), 'base64').toString('utf8').split('\n');

const conf = JSON.parse(readFileSync('src-tauri/tauri.conf.json', 'utf8')) as {
  plugins: { updater: { pubkey: string } };
};
const pub = Buffer.from(lines(conf.plugins.updater.pubkey)[1], 'base64');
if (pub.subarray(0, 2).toString() !== 'Ed') throw new Error('unexpected pubkey format');
const pubKeyId = pub.subarray(2, 10);
const key = createPublicKey({
  key: { kty: 'OKP', crv: 'Ed25519', x: pub.subarray(10, 42).toString('base64url') },
  format: 'jwk',
});

let failed = false;
for (const file of process.argv.slice(2)) {
  try {
    const [, sigLine, trustedLine, globalLine] = lines(readFileSync(`${file}.sig`, 'utf8'));
    const sig = Buffer.from(sigLine, 'base64');
    const alg = sig.subarray(0, 2).toString();
    if (!sig.subarray(2, 10).equals(pubKeyId)) throw new Error('signed with a different key');
    const data = readFileSync(file);
    const message = alg === 'ED' ? createHash('blake2b512').update(data).digest() : data;
    if (!verify(null, message, key, sig.subarray(10, 74))) throw new Error('bad file signature');
    const trusted = trustedLine.replace(/^trusted comment: /, '');
    const global = Buffer.concat([sig.subarray(10, 74), Buffer.from(trusted)]);
    if (!verify(null, global, key, Buffer.from(globalLine, 'base64'))) {
      throw new Error('bad trusted comment signature');
    }
    console.log(`signature ok: ${file}`);
  } catch (e) {
    failed = true;
    console.error(`signature FAILED: ${file}: ${(e as Error).message}`);
  }
}
process.exit(failed ? 1 : 0);
