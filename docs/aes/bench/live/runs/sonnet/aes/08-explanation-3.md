Your build is slow for two reasons: `npm ci` runs on every build, and Docker uploads `node_modules` (1.2 GB) as build context each time.

The Dockerfile runs `COPY . .` before `RUN npm ci`. Any file change invalidates that layer's cache, so `npm ci` reinstalls all dependencies on every build, even when only your code changed.

To fix this, copy the dependency files first and install, then copy the rest:

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

Your project also has no `.dockerignore`. Create one with this line so Docker stops uploading `node_modules`:

```
node_modules
```

With both changes, I expect code-only builds to take 1 to 2 minutes, down from 9. Not verified: I have not run the build. Builds that change `package.json` or `package-lock.json` will still run the full install.
