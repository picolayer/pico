Two problems in the Dockerfile are causing most of the 9-minute build.

**1. `COPY . .` runs before `RUN npm ci`, which breaks the layer cache**

Docker caches each layer until one of its inputs changes. Because the whole source tree is copied before installing dependencies, editing any file invalidates that layer, so `npm ci` reinstalls everything on every build.

Fix: copy only the manifest files first, install, then copy the rest:

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

Now `npm ci` only reruns when `package.json` or `package-lock.json` changes.

**2. No `.dockerignore`, so `node_modules` is sent as build context**

Without a `.dockerignore`, Docker uploads your local `node_modules` (about 1.2 GB) to the build daemon on every build. The image doesn't even use it, since `npm ci` installs its own.

Fix: add a `.dockerignore` in the project root:

```
node_modules
```

You may also want to add `.git`, build output directories, and local `.env` files.

**Expected result**

With both changes, builds where only code changed should drop to roughly 1–2 minutes. That's an estimate I haven't measured, so time a build before and after to confirm. Builds that change dependencies will still run `npm ci` and take longer.
