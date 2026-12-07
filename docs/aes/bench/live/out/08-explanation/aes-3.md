Your 9-minute build has two causes: `npm ci` runs on every build, and Docker uploads 1.2 GB of `node_modules` each time.

First, the Dockerfile runs `COPY . .` before `RUN npm ci`. Any file change invalidates that layer, so Docker reruns `npm ci` even when your dependencies have not changed. Copy the package files first so the install layer stays cached:

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

Second, the repo has no `.dockerignore`, so Docker sends `node_modules` (1.2 GB) as build context on every build. Add a `.dockerignore` file at the repo root:

```
node_modules
```

With both changes, I expect builds that change only code to take 1 to 2 minutes. Not verified: I have not run a build with these changes.
