Changing the token for the staging webhook takes about 5 minutes. Do these steps in this order:

1. **Make a new token:**
   ```
   acme tokens create --env staging --name webhook
   ```
   Keep the new token, and the id of the old one, for steps 2 and 5.

2. **Put the new token in Secrets Manager:**
   ```
   aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>
   ```

3. **Give the webhook pods a new start:**
   ```
   kubectl rollout restart deploy/webhook -n staging
   ```
   The pods take 1 to 2 minutes to come back.

4. **See that the webhook is working:**
   ```
   curl -fsS https://staging.example.com/webhook/health
   ```
   The answer has to be 200. If it is not 200, do not go on to step 5.

5. **Take away the old token:**
   ```
   acme tokens revoke <old-id>
   ```
   Do this step only after step 4 gives back 200. If you do it before, the webhook will come to a stop.
