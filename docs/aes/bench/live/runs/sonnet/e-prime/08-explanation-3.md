Two problems in your Dockerfile combine to make the 9-minute build.

**1. Layer cache invalidation.** The Dockerfile runs `COPY . .` before `RUN npm ci`. Any file change, even one line of source code, invalidates that layer and every layer after it, so `npm ci` reinstalls all dependencies on every build.

Fix: copy only the dependency manifests first, install, then copy the rest.

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

With this order, Docker reuses the cached `npm ci` layer until you change `package.json` or `package-lock.json`.

**2. No `.dockerignore`.** Without one, Docker uploads your entire directory as build context, including `node_modules` at 1.2 GB, on every build. The image then reinstalls those dependencies anyway.

Fix: add a `.dockerignore` file next to the Dockerfile containing at least:

```
node_modules
```

You may want to add `.git` and any build output directories too.

**Expected result.** With both changes, I expect code-only builds to take 1 to 2 minutes. I have not measured that, so treat it as an estimate. Builds after a dependency change will still run the full `npm ci`.

I can make both edits for you if you like.
