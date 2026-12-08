Two issues in the Dockerfile account for most of the 9-minute build.

**1. `COPY . .` runs before `RUN npm ci`, so the layer cache never helps.**

Docker reuses a cached layer only when nothing that layer depends on has changed. `COPY . .` pulls in the whole project, so editing any file invalidates that layer and every layer after it. As a result, `npm ci` reinstalls every dependency on every build.

To fix this, copy the manifest files first, install, then copy the rest:

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

Docker will then rerun `npm ci` only when `package.json` or `package-lock.json` changes. Code-only edits will reuse the cached install.

**2. With no `.dockerignore`, Docker uploads `node_modules` (1.2 GB) on every build.**

Before the build starts, Docker sends the whole directory to the daemon as build context. Without a `.dockerignore`, that includes your local `node_modules`. The image doesn't need it, since `npm ci` installs a fresh copy inside the container.

To fix this, add a `.dockerignore` at the project root:

```
node_modules
```

You might also add other directories the image doesn't need, such as `.git` or local build output.

**Expected result**

With both changes, I'd estimate builds after code-only edits will drop to about 1–2 minutes. I haven't measured that, so time a build after the changes to confirm.
