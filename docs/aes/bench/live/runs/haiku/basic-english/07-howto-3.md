It takes about 5 minutes. Do these steps in order.

**Step 1. Make a new token:**

```
acme tokens create --env staging --name webhook
```

**Step 2. Put the new token in the secret store:**

```
aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>
```

**Step 3. Make the webhook get the new token. Do this command:**

```
kubectl rollout restart deploy/webhook -n staging
```

The pods take 1 to 2 minutes to come back.

**Step 4. See if the webhook is working. This command will give back 200:**

```
curl -fsS https://staging.example.com/webhook/health
```

**Step 5. Only when step 4 gives 200, turn off the old token:**

```
acme tokens revoke <old-id>
```

Do not do step 5 before step 4. If you turn off the old token first, the webhook will stop working.
