There are two reasons your build takes 9 minutes.

**1. The order of the steps keeps the cache from working**

Your Dockerfile has `COPY . .` before `RUN npm ci`. Docker keeps a cache for every layer, but when any file is changed, the `COPY . .` layer is new. Every step after it then has to be done again, so `npm ci` gets all the packages again on every build, even when only your code is changed.

Put the package files in first, and the rest of the code after `npm ci`:

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

Now `npm ci` will only go again when `package.json` or `package-lock.json` is changed.

**2. Docker sends `node_modules` with every build**

There is no `.dockerignore` file, so on every build Docker sends all of `node_modules` (1.2 GB) as build context. Make a `.dockerignore` file next to the Dockerfile, with this line:

```
node_modules
```

**What to expect**

With these two changes, builds where only the code is changed may come down to 1 to 2 minutes. I have not made a test of this, so take a measure after you make the changes.
