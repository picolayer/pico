Your 9-minute build has two causes: `npm ci` runs on every build, and Docker uploads your 1.2 GB `node_modules` folder each time.

The first cause is the order of steps in your Dockerfile. It runs `COPY . .` before `RUN npm ci`. Any change to any file invalidates the layer cache at that `COPY` step, so `npm ci` reinstalls all dependencies on every build. Copy the package files first, install, and then copy the rest:

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

With this order, Docker reuses the cached `npm ci` layer until `package.json` or `package-lock.json` changes.

The second cause is the missing `.dockerignore` file. Without it, Docker sends your whole directory as build context, including the 1.2 GB `node_modules` folder. Add a `.dockerignore` file next to your Dockerfile with this line:

```
node_modules
```

With both changes, I expect builds that change only code to take 1 to 2 minutes. Not verified: I have not run a build to measure this.
