Your build is slow for two reasons. Both are in your Dockerfile setup, and both are quick to fix.

## 1. `npm ci` runs on every build

Your Dockerfile runs `COPY . .` before `RUN npm ci`. Docker caches each step, called a layer. When you change any file, the `COPY . .` layer changes, so Docker throws away the cache for every step after it. That means `npm ci` reinstalls all your packages every time, even when your dependencies stay the same.

**Fix:** Copy only the package files first, install, then copy the rest.

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

Now Docker reruns `npm ci` only when `package.json` or `package-lock.json` changes.

## 2. Docker uploads 1.2 GB of `node_modules` every build

You have no `.dockerignore` file. At the start of each build, Docker sends your project folder to the build engine. This upload is called the build context. Without a `.dockerignore`, the context includes your local `node_modules` folder, which is 1.2 GB.

**Fix:** Add a `.dockerignore` file in the same folder as your Dockerfile:

```
node_modules
```

## What to expect

Your build takes 9 minutes now. With both changes, I expect builds where you change only code to take about 1 to 2 minutes. I have not measured this, so please time a build after you make the changes. Builds where you change dependencies still run `npm ci` and take longer.
