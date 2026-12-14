Rotating the staging webhook token takes about 5 minutes. Run the steps in order.

**Important:** Revoke the old token only after the health check passes in step 4. If you revoke it earlier, the webhook stops working.

1. **Create a new token.**

   ```sh
   acme tokens create --env staging --name webhook
   ```

   Copy the new token value from the output. You need it in step 2.

2. **Store the new token in AWS Secrets Manager.**

   ```sh
   aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>
   ```

   Replace `<new-token>` with the value from step 1.

3. **Restart the webhook.**

   ```sh
   kubectl rollout restart deploy/webhook -n staging
   ```

   The pods take 1 to 2 minutes to restart. Wait for them to finish.

4. **Check that the webhook is healthy.**

   ```sh
   curl -fsS https://staging.example.com/webhook/health
   ```

   The response must return HTTP status 200. If it does not, stop here. Keep the old token active and investigate.

5. **Revoke the old token.**

   ```sh
   acme tokens revoke <old-id>
   ```

   Replace `<old-id>` with the ID of the old token.
