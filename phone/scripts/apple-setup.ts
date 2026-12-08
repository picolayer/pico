// Pico's Apple setup for the iPhone app, through the App Store Connect API: what TestFlight, its
// notifications and its Dynamic Island need, made for Pico alone (never another app's
// certificates). Run it again any time: it makes only what's missing.
//
//   bun phone/scripts/apple-setup.ts --key-id <id> --issuer <issuer id> [--github]
//
// The API key is "Pico CI" (Admin), its .p8 file in ~/Library/Application Support/pico-signing/
// with the keys made there for Pico's certificates. It:
//   1. registers the app ids, com.picolayer.Pico (Push Notifications, Time Sensitive
//      Notifications), com.picolayer.Pico.Activity (its Live Activity and controls) and
//      com.picolayer.Pico.Camera (its camera on the lock screen);
//   2. makes the Apple Distribution certificate from pico-signing's own key (apple-distribution.csr)
//      and puts it, with its key, in the login keychain;
//   3. makes the App Store profiles ("Pico App Store", "Pico Activity App Store", "Pico Camera
//      App Store") and installs them;
//   4. says whether the App Store Connect app is there (it can only be made on the website);
//   5. with --github, sets the release workflow's secrets (CONTRIBUTING.md).
import { createPrivateKey, randomBytes, sign } from 'node:crypto'
import { existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs'
import { homedir } from 'node:os'
import { join } from 'node:path'

const TEAM = 'YT4AC6762J'
const APP = 'com.picolayer.Pico'
const ACTIVITY = 'com.picolayer.Pico.Activity'
const CAMERA = 'com.picolayer.Pico.Camera'
const PROFILES = {
  [APP]: 'Pico App Store',
  [ACTIVITY]: 'Pico Activity App Store',
  [CAMERA]: 'Pico Camera App Store',
} as const
const SIGNING = join(homedir(), 'Library/Application Support/pico-signing')
const INSTALLED = join(homedir(), 'Library/Developer/Xcode/UserData/Provisioning Profiles')

const args = process.argv.slice(2)
const arg = (name: string) => {
  const i = args.indexOf(name)
  return i >= 0 ? args[i + 1] : undefined
}
const keyId = arg('--key-id')
const issuer = arg('--issuer')
if (!keyId || !issuer) {
  console.error('usage: bun phone/scripts/apple-setup.ts --key-id <id> --issuer <issuer id> [--github]')
  process.exit(2)
}
const keyPath = arg('--key') ?? join(SIGNING, `AuthKey_${keyId}.p8`)
if (!existsSync(keyPath)) {
  console.error(`No API key at ${keyPath}: download it from App Store Connect (Users and Access → Integrations) there.`)
  process.exit(1)
}
const apiKey = createPrivateKey(readFileSync(keyPath, 'utf8'))

const b64url = (b: Buffer | string) => Buffer.from(b).toString('base64url')
function jwt() {
  const now = Math.floor(Date.now() / 1000)
  const head = b64url(JSON.stringify({ alg: 'ES256', kid: keyId, typ: 'JWT' }))
  const body = b64url(JSON.stringify({ iss: issuer, iat: now, exp: now + 15 * 60, aud: 'appstoreconnect-v1' }))
  const sig = sign('sha256', Buffer.from(`${head}.${body}`), { key: apiKey, dsaEncoding: 'ieee-p1363' })
  return `${head}.${body}.${b64url(sig)}`
}

type Resource = { id: string; type: string; attributes: Record<string, any>; relationships?: any }
async function api(method: string, path: string, body?: unknown): Promise<any> {
  const res = await fetch(`https://api.appstoreconnect.apple.com${path}`, {
    method,
    headers: { authorization: `Bearer ${jwt()}`, 'content-type': 'application/json' },
    body: body ? JSON.stringify(body) : undefined,
  })
  const text = await res.text()
  if (!res.ok) {
    const errors = (() => {
      try {
        return JSON.parse(text).errors.map((e: any) => `${e.title}: ${e.detail}`).join('; ')
      } catch {
        return text
      }
    })()
    throw new Error(`${method} ${path}: ${res.status} ${errors}`)
  }
  return text ? JSON.parse(text) : {}
}
const run = (cmd: string[], input?: string) => {
  const p = Bun.spawnSync(cmd, { stdin: input ? Buffer.from(input) : undefined, stderr: 'pipe' })
  if (p.exitCode !== 0) throw new Error(`${cmd[0]} ${cmd[1] ?? ''}: ${p.stderr.toString().trim()}`)
  return p.stdout.toString()
}

// 1. The app ids and their capabilities.
async function bundleId(identifier: string, name: string): Promise<Resource> {
  const found: Resource[] = (await api('GET', `/v1/bundleIds?filter[identifier]=${identifier}&limit=200`)).data
  const exact = found.find((b) => b.attributes.identifier === identifier)
  if (exact) return exact
  console.log(`Registering ${identifier}`)
  const made = await api('POST', '/v1/bundleIds', {
    data: { type: 'bundleIds', attributes: { identifier, name, platform: 'IOS' } },
  })
  return made.data
}
async function capability(bundle: Resource, type: string) {
  const have: Resource[] = (await api('GET', `/v1/bundleIds/${bundle.id}/bundleIdCapabilities`)).data
  if (have.some((c) => c.attributes.capabilityType === type)) return
  console.log(`Turning on ${type} for ${bundle.attributes.identifier}`)
  await api('POST', '/v1/bundleIdCapabilities', {
    data: {
      type: 'bundleIdCapabilities',
      attributes: { capabilityType: type },
      relationships: { bundleId: { data: { type: 'bundleIds', id: bundle.id } } },
    },
  })
}
const app = await bundleId(APP, 'Pico')
const activity = await bundleId(ACTIVITY, 'Pico Activity')
const camera = await bundleId(CAMERA, 'Pico Camera')
await capability(app, 'PUSH_NOTIFICATIONS')
await capability(app, 'USERNOTIFICATIONS_TIMESENSITIVE')
console.log(`App ids: ${APP}, ${ACTIVITY}, ${CAMERA}`)

// 2. The Apple Distribution certificate, for pico-signing's own key.
const keyFile = join(SIGNING, 'apple-distribution.key')
const ours = run(['openssl', 'pkey', '-in', keyFile, '-pubout'])
const certs: Resource[] = (await api('GET', '/v1/certificates?filter[certificateType]=DISTRIBUTION&limit=200')).data
const pubkeyOf = (der: string) => {
  const pem = `-----BEGIN CERTIFICATE-----\n${der.match(/.{1,64}/g)!.join('\n')}\n-----END CERTIFICATE-----\n`
  return run(['openssl', 'x509', '-noout', '-pubkey'], pem)
}
let cert = certs.find((c) => c.attributes.certificateContent && pubkeyOf(c.attributes.certificateContent) === ours)
if (!cert) {
  console.log('Making the Apple Distribution certificate from pico-signing/apple-distribution.csr')
  const csr = readFileSync(join(SIGNING, 'apple-distribution.csr'), 'utf8')
  cert = (await api('POST', '/v1/certificates', {
    data: { type: 'certificates', attributes: { certificateType: 'DISTRIBUTION', csrContent: csr } },
  })).data as Resource
}
const certPem = `-----BEGIN CERTIFICATE-----\n${cert.attributes.certificateContent.match(/.{1,64}/g).join('\n')}\n-----END CERTIFICATE-----\n`
writeFileSync(join(SIGNING, 'apple-distribution.pem'), certPem)
console.log(`Certificate: ${cert.attributes.name} (${cert.attributes.serialNumber}), until ${cert.attributes.expirationDate}`)

// It and its key as a .p12 (for the keychain here, and for CI), under a password of its own.
const p12Path = join(SIGNING, 'apple-distribution.p12')
const passPath = join(SIGNING, 'apple-distribution.p12.password')
if (!existsSync(passPath)) writeFileSync(passPath, randomBytes(24).toString('base64url'), { mode: 0o600 })
const p12Pass = readFileSync(passPath, 'utf8').trim()
// Algorithms the macOS keychain reads.
run(['openssl', 'pkcs12', '-export', '-keypbe', 'PBE-SHA1-3DES', '-certpbe', 'PBE-SHA1-3DES', '-macalg', 'sha1', '-inkey', keyFile, '-in', join(SIGNING, 'apple-distribution.pem'),
  '-name', 'Pico Apple Distribution', '-out', p12Path, '-passout', `pass:${p12Pass}`])
run(['chmod', '600', p12Path])
// The keychain lists identities by their certificate's SHA-1.
const sha1 = run(['openssl', 'x509', '-noout', '-fingerprint', '-sha1'], certPem).split('=')[1]!.replaceAll(':', '').trim()
const identities = run(['security', 'find-identity', '-v', '-p', 'codesigning'])
if (!identities.toUpperCase().includes(sha1.toUpperCase())) {
  run(['security', 'import', p12Path, '-P', p12Pass, '-T', '/usr/bin/codesign', '-T', '/usr/bin/security'])
  console.log('Put it in the login keychain.')
}

// 3. The App Store profiles, made with this certificate and installed.
mkdirSync(INSTALLED, { recursive: true })
const profileFiles: Record<string, string> = {}
for (const [bundle, name] of [
  [app, PROFILES[APP]],
  [activity, PROFILES[ACTIVITY]],
  [camera, PROFILES[CAMERA]],
] as const) {
  const found: Resource[] = (await api('GET', `/v1/profiles?filter[name]=${encodeURIComponent(name)}&include=certificates&limit=50`)).data
  let profile = found.find(
    (p) =>
      p.attributes.name === name &&
      p.attributes.profileState === 'ACTIVE' &&
      p.relationships?.certificates?.data?.some((c: any) => c.id === cert!.id),
  )
  if (!profile) {
    // One made before its app id's capabilities changed, or for another certificate: made again.
    for (const old of found.filter((p) => p.attributes.name === name)) {
      console.log(`Deleting the old profile ${name} (${old.attributes.profileState})`)
      await api('DELETE', `/v1/profiles/${old.id}`)
    }
    console.log(`Making the profile ${name}`)
    profile = (await api('POST', '/v1/profiles', {
      data: {
        type: 'profiles',
        attributes: { name, profileType: 'IOS_APP_STORE' },
        relationships: {
          bundleId: { data: { type: 'bundleIds', id: bundle.id } },
          certificates: { data: [{ type: 'certificates', id: cert.id }] },
        },
      },
    })).data as Resource
  }
  const content = Buffer.from(profile.attributes.profileContent, 'base64')
  const file = join(SIGNING, `${name.replaceAll(' ', '-')}.mobileprovision`)
  writeFileSync(file, content)
  writeFileSync(join(INSTALLED, `${profile.attributes.uuid}.mobileprovision`), content)
  profileFiles[bundle.attributes.identifier] = file
  console.log(`Profile: ${name} (${profile.attributes.uuid}), until ${profile.attributes.expirationDate}`)
}

// 4. The app in App Store Connect.
const apps: Resource[] = (await api('GET', `/v1/apps?filter[bundleId]=${APP}`)).data
const listed = apps.find((a) => a.attributes.bundleId === APP)
console.log(
  listed
    ? `App Store Connect: "${listed.attributes.name}" (${listed.id})`
    : 'App Store Connect: no app for com.picolayer.Pico yet. Make it at appstoreconnect.apple.com → Apps → + → New App.',
)

// 5. The release workflow's secrets.
if (args.includes('--github')) {
  const secret = (name: string, value: string) => {
    run(['gh', 'secret', 'set', name], value)
    console.log(`GitHub secret ${name} set.`)
  }
  const b64 = (path: string) => readFileSync(path).toString('base64')
  secret('APPLE_TEAM_ID', TEAM)
  secret('IOS_DIST_P12', b64(p12Path))
  secret('IOS_DIST_PASSWORD', p12Pass)
  secret('IOS_PROFILE', b64(profileFiles[APP]))
  secret('IOS_ACTIVITY_PROFILE', b64(profileFiles[ACTIVITY]))
  secret('IOS_CAMERA_PROFILE', b64(profileFiles[CAMERA]))
  secret('ASC_KEY_ID', keyId)
  secret('ASC_ISSUER_ID', issuer)
  secret('ASC_KEY_P8', b64(keyPath))
  secret('KEYCHAIN_PASSWORD', randomBytes(24).toString('base64url'))
}
