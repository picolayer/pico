Two problems in the Dockerfile account for most of the 9 minutes.

**1. `npm ci` runs on every build**

The Dockerfile runs `COPY . .` before `RUN npm ci`. Docker invalidates a layer's cache whenever any of its input files change, so editing a single source file forces `npm ci` to reinstall every dependency from scratch. Copy the package files first, install, then copy everything else:

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

Docker now reuses the cached `npm ci` layer unless `package.json` or `package-lock.json` changes.

**2. Docker uploads `node_modules` as build context**

Without a `.dockerignore` file, Docker sends the entire project directory to the build daemon, including the 1.2 GB `node_modules` folder, before it even starts the first step. Add a `.dockerignore` at the project root:

```
node_modules
```

The image doesn't need the local `node_modules` anyway, because `npm ci` installs dependencies inside the container. You may also want to add `.git` and any build output folders.

**Expected result**

With both changes, I'd expect builds that only touch code to take roughly 1 to 2 minutes. I haven't measured that, so treat it as an estimate. Builds that change dependencies will still run `npm ci` and take longer.
