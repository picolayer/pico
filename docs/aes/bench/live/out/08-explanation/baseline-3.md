Two causes. Together they make every build start from scratch.

**1. `COPY . .` comes before `npm ci`, so the dependency cache breaks on every change.**
Docker caches layers in order. Because the whole source tree is copied before installing, editing any file invalidates the layer, and `npm ci` reruns every time. Copy only the manifests first:

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

Now `npm ci` reruns only when the lockfile changes.

**2. There's no `.dockerignore`, so 1.2 GB of `node_modules` is uploaded each build.**
Docker sends the whole directory as build context before step one. Add a `.dockerignore`:

```
node_modules
```

The image doesn't need your local `node_modules` anyway, since `npm ci` installs fresh.

**Expected result:** builds that only change code should drop from about 9 minutes to roughly 1–2. That's an estimate; I haven't measured it. Builds that change dependencies will still run `npm ci` and take longer.

Want me to make both changes and time a build to confirm?
