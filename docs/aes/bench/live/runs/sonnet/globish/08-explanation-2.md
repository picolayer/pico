Your build takes 9 minutes for two reasons. I found both in your Dockerfile.

**1. The cache breaks too early.**
Your Dockerfile runs `COPY . .` before `RUN npm ci`. When any file changes, Docker must run `npm ci` again. This happens on every build, even when only your code changed.

Fix: copy the package files first, then install, then copy the rest.

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

Now Docker reuses the `npm ci` layer. It runs `npm ci` again only when the package files change.

**2. There is no `.dockerignore` file.**
Docker sends your whole folder to the build as "build context". This includes `node_modules`, which is 1.2 GB. Docker uploads it on every build.

Fix: create a file named `.dockerignore` with this line:

```
node_modules
```

**Expected result:**
With both changes, a build with only code changes should take 1 to 2 minutes. I have not measured this. It is my estimate. Please run a build after the changes and check the real time.

The first build after the change will still be slow. It must fill the cache. Later builds will be faster.
