Two problems in your Dockerfile combine to make the 9-minute build.

**1. Layer cache invalidation.** The Dockerfile runs `COPY . .` before `RUN npm ci`. Any file change, even one line of source code, invalidates the cache for that layer and every layer after it. So `npm ci` reinstalls all dependencies on every build.

Fix: copy only the dependency manifests first, install, then copy the rest.

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

Now Docker reuses the cached `npm ci` layer until you change `package.json` or `package-lock.json`.

**2. No `.dockerignore`.** Without one, Docker uploads your whole directory as build context, including `node_modules` at 1.2 GB. It does this on every build, and `npm ci` rebuilds that directory inside the image anyway.

Fix: add a `.dockerignore` file next to the Dockerfile containing:

```
node_modules
```

You might also add `.git` and any build output directories, since they likewise have no use inside the image.

**Expected result.** With both changes, I expect code-only builds to take 1 to 2 minutes. I have not measured that, so treat it as an estimate. Builds that change dependencies will still run the full `npm ci`.

I can make both edits for you if you like.
