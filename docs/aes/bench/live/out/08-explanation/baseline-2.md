Two things in the Dockerfile cause most of the 9 minutes:

**1. `npm ci` runs on every build.**
`COPY . .` comes before `RUN npm ci`, so any file change invalidates the cache and the dependencies reinstall. Copy the manifests first:

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

Now `npm ci` only reruns when the lockfile changes.

**2. 1.2 GB of `node_modules` is uploaded each build.**
There's no `.dockerignore`, so the local `node_modules` is sent as build context every time. Add a `.dockerignore`:

```
node_modules
```

**Expected result:** builds with only code changes should drop to roughly 1–2 minutes. I haven't measured this, so time a build after the change to confirm.

Want me to make both edits?
