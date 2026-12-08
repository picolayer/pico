You can rotate the token in about 5 minutes. Follow these steps in order.

**1. Create a new token.**

```
acme tokens create --env staging --name webhook
```

Write down the new token. Also write down the id of the old token. You need the old id in step 5.

**2. Store the new token in Secrets Manager.**

```
aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>
```

Put your new token in place of `<new-token>`.

**3. Restart the webhook.**

```
kubectl rollout restart deploy/webhook -n staging
```

The pods need 1 to 2 minutes to start again. Wait for them before you go to step 4.

**4. Check that the webhook works.**

```
curl -fsS https://staging.example.com/webhook/health
```

This command must return 200. If it does not return 200, stop here. Do not go to step 5.

**5. Revoke the old token.**

```
acme tokens revoke <old-id>
```

Put the old token id in place of `<old-id>`.

**Important:** Do step 5 only after step 4 passes. If you revoke the old token too early, the webhook stops working.
