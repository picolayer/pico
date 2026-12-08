Your 9-minute build has two causes: `npm ci` runs on every build, and Docker uploads 1.2 GB of `node_modules` as build context each time.

The first cause is the order of steps in your Dockerfile. It runs `COPY . .` before `RUN npm ci`, so any file change invalidates the layer cache, and `npm ci` runs again. To fix it, copy only the package files first, install, and then copy the rest:

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

With this order, Docker reuses the cached `npm ci` layer unless `package.json` or `package-lock.json` changes.

The second cause is that you have no `.dockerignore` file. Docker sends the whole directory as build context, including the 1.2 GB `node_modules` folder. To fix it, add a `.dockerignore` file in the same directory as the Dockerfile:

```
node_modules
```

With both changes, I estimate that builds where only code changes will take 1 to 2 minutes. Not verified: I have not run or measured a build with these changes.
