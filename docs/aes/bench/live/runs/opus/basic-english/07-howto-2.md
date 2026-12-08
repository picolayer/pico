This takes about 5 minutes. Do these steps in this order.

**1. Make a new token:**
```
acme tokens create --env staging --name webhook
```

**2. Put the new token in the secret store:**
```
aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>
```
Put your new token in place of `<new-token>`.

**3. Give the webhook a new start:**
```
kubectl rollout restart deploy/webhook -n staging
```
The pods take 1 to 2 minutes to come back.

**4. Make a test:**
```
curl -fsS https://staging.example.com/webhook/health
```
The answer has to be 200. If it is not 200, do not go on to step 5.

**5. Take away the old token:**
```
acme tokens revoke <old-id>
```
Do this only after the test in step 4 is good. If you do it before, the webhook will come to a stop.
