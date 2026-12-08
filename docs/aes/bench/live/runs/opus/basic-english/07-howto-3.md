This takes about 5 minutes. Do the steps in this order.

**1. Make a new token**
```
acme tokens create --env staging --name webhook
```
Keep the new token. Also keep the id of the old token, as you will have to give it in step 5.

**2. Put the new token in the secret store**
```
aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>
```
Put the new token in place of `<new-token>`.

**3. Give the webhook a new start**
```
kubectl rollout restart deploy/webhook -n staging
```
The pods will be back in 1 to 2 minutes.

**4. Make a test**
```
curl -fsS https://staging.example.com/webhook/health
```
The answer has to be `200`. If it is not `200`, do not go on to step 5.

**5. Take away the old token**
```
acme tokens revoke <old-id>
```
Put the id of the old token in place of `<old-id>`. Do this only after the test in step 4 is good. If you take away the old token before then, the webhook will come to a stop.
