Your build takes 9 minutes for two reasons. Both are in how the Dockerfile and build folder are set up, and both are quick to fix.

## 1. npm ci runs on every build

Your Dockerfile copies all your files before it installs packages:

```dockerfile
COPY . .
RUN npm ci
```

Docker saves each step as a cached layer. When a copied file changes, Docker rebuilds that step and every step after it. Here, any change to any file forces `npm ci` to run again, even if your packages did not change.

**Fix:** Copy only the package files first, install, and then copy the rest:

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

Now `npm ci` reruns only when `package.json` or `package-lock.json` changes.

## 2. Docker uploads 1.2 GB of node_modules every time

You have no `.dockerignore` file. So Docker sends your whole folder to the build, including the 1.2 GB `node_modules` folder. It does this before the build even starts.

**Fix:** Add a `.dockerignore` file next to your Dockerfile:

```
node_modules
```

The container builds its own `node_modules` with `npm ci`, so it does not need your local copy.

## What to expect

With both changes, I expect builds that change only code to take 1 to 2 minutes. I have not measured this, so please time a build after you make the changes. Builds that change your packages will still run `npm ci` and take longer.
