Your build takes 9 minutes. I found two main problems in your Dockerfile.

**Problem 1: Docker runs `npm ci` on every build.**

Your Dockerfile runs `COPY . .` before `RUN npm ci`. Docker saves each step in a cache. When you change any file, the `COPY . .` step changes. Then Docker must run every step after it again. So `npm ci` runs every time, even when your packages did not change.

Fix: copy the package files first. Then install. Then copy the rest of the code.

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

Now Docker runs `npm ci` only when `package.json` or `package-lock.json` changes.

**Problem 2: Docker sends `node_modules` with every build.**

You have no `.dockerignore` file. So Docker sends your whole folder to the build. This includes `node_modules`, which is 1.2 GB. Docker sends this 1.2 GB every time you build.

Fix: add a file named `.dockerignore` in the same folder as your Dockerfile:

```
node_modules
```

You do not need the local `node_modules` in the image, because `npm ci` installs the packages inside the image.

**What to expect**

With both changes, a build with code changes only should take about 1 to 2 minutes. This number is an estimate. I did not measure it. Please run a build after the changes and check the real time.
