Two problems in your Dockerfile combine to make the 9-minute build.

**1. Layer cache invalidation.** The Dockerfile runs `COPY . .` before `RUN npm ci`. Any file change, even a one-line edit to source code, invalidates that layer and every layer after it, so `npm ci` reinstalls all dependencies on every build.

Fix: copy only the dependency manifests first, install, then copy the rest.

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

With this order, Docker reuses the cached `npm ci` layer until `package.json` or `package-lock.json` changes.

**2. No `.dockerignore`.** Without one, Docker uploads your whole directory as build context on every build, including `node_modules` at 1.2 GB. The install step in the image replaces those files anyway, so the upload only costs time.

Fix: add a `.dockerignore` file next to the Dockerfile with at least:

```
node_modules
```

You may also want to add `.git` and any build output directories, since they add to the context too.

**Expected result.** With both changes, I expect code-only builds to take 1 to 2 minutes. I have not measured that, so treat it as an estimate. Builds that change dependencies will still run the full `npm ci`.

I can make both edits for you if you like.
