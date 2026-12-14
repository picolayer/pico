It takes about 5 minutes. Follow these steps in order.

**Step 1. Make a new token.**

```
acme tokens create --env staging --name webhook
```

This gives you a new token. Keep it for step 2. Keep the old token too, for step 5.

**Step 2. Put the new token in the secret store.**

```
aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>
```

Put the new token in place of `<new-token>`.

**Step 3. Make the webhook come back with the new token.**

```
kubectl rollout restart deploy/webhook -n staging
```

The pods take 1 to 2 minutes to come back. Let them finish before you go on.

**Step 4. Check that the webhook works.**

```
curl -fsS https://staging.example.com/webhook/health
```

The answer has to be 200. If you get 200, the webhook is working with the new token. If you do not get 200, stop here and do not go on to step 5.

**Step 5. Take away the old token.**

```
acme tokens revoke <old-id>
```

Put the id of the old token in place of `<old-id>`. Only do this after step 4 gives 200. If you take away the old token first, the webhook will stop working.
