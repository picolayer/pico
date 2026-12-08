Your build takes 9 minutes because of two problems in the Dockerfile setup.

**Problem 1: the order of the steps.**
The Dockerfile runs `COPY . .` before `RUN npm ci`. Docker saves each step as a layer and reuses it when nothing changed. But `COPY . .` copies all your files. So when you change any file, Docker cannot reuse that layer. It then runs `npm ci` again on every build, even when your packages did not change.

**Fix:** copy only the package files first, then install, then copy the rest.

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

Now Docker runs `npm ci` again only when `package.json` or `package-lock.json` changes.

**Problem 2: there is no `.dockerignore` file.**
Without it, Docker sends your whole folder to the build, including `node_modules`. That folder is 1.2 GB. Docker uploads it on every build, and the build needs none of it, because `npm ci` installs the packages again.

**Fix:** create a file named `.dockerignore` in the same folder as the Dockerfile. Put this line in it:

```
node_modules
```

**Expected result:** with both changes, a build after a code-only change should take about 1 to 2 minutes. I have not measured this. It is my estimate. Please time the build after you make the changes, and tell me the result.

The first build after the change will still be slow, because Docker must fill the cache once.
