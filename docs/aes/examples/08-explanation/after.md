The build takes 9 minutes because `npm ci` runs every time. Your `Dockerfile` copies the whole project before it installs packages, so any file change throws away the cached install.

Copy the package files first, install, then copy the rest:

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

Also add a `.dockerignore` that lists `node_modules`. Without it, Docker uploads 1.2 GB of `node_modules` at the start of every build.

With both changes, a build after a code-only change should take 1 to 2 minutes. I have not measured that.
