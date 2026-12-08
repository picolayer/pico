Your build takes 9 minutes. I read your Dockerfile and found two problems.

**Problem 1: The order of the steps breaks the cache.**

Docker saves each step as a "layer" in its cache. If the files for a step do not change, Docker uses the saved layer. Then the step does not run again.

Your Dockerfile runs `COPY . .` before `RUN npm ci`. So a change to any file in your project changes the `COPY` layer. Docker then cannot use the cache for the next steps. This means `npm ci` runs again on every build, even when your packages did not change.

The fix: copy only the package files first. Then install. Then copy the rest of the code.

```dockerfile
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
```

Now `npm ci` runs only when `package.json` or `package-lock.json` changes.

**Problem 2: Docker sends `node_modules` on every build.**

You have no `.dockerignore` file. So Docker sends your full project folder to the build. This is the "build context." Your folder includes `node_modules`, which is 1.2 GB. Docker sends these 1.2 GB on every build.

The fix: add a file named `.dockerignore` in the project root, with this line:

```
node_modules
```

You do not need the local `node_modules`, because `npm ci` installs the packages inside the image.

**What to expect**

With both changes, a build with only code changes should take about 1 to 2 minutes. Please note: this number is my estimate. I did not measure it. A build with package changes will still run `npm ci`, so it will take longer.

I can make these two changes for you. Do you want me to do that?
