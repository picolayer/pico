This job takes about 5 minutes. Do the steps in this order.

1. Make a new token:
   ```
   acme tokens create --env staging --name webhook
   ```

2. Save the new token in the secret store:
   ```
   aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>
   ```
   Replace `<new-token>` with the token from step 1.

3. Restart the webhook:
   ```
   kubectl rollout restart deploy/webhook -n staging
   ```
   The pods need 1 to 2 minutes to come back.

4. Check that the webhook works:
   ```
   curl -fsS https://staging.example.com/webhook/health
   ```
   The answer must be status 200.

5. Revoke the old token:
   ```
   acme tokens revoke <old-id>
   ```
   Replace `<old-id>` with the id of the old token.

**Important:** Do step 5 only after step 4 passes. If you revoke the old token too early, the webhook stops working. If step 4 does not return 200, keep the old token active and find the problem first.
