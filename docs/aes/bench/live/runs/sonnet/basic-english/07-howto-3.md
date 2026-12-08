This will take about 5 minutes. Do the steps in this order.

1. Make a new token:

   `acme tokens create --env staging --name webhook`

2. Put the new token in the secret store:

   `aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>`

3. Make the pods come up again with the new token:

   `kubectl rollout restart deploy/webhook -n staging`

   The pods take 1 to 2 minutes to come back.

4. See that the webhook is well:

   `curl -fsS https://staging.example.com/webhook/health`

   It has to give back 200.

5. Take away the old token:

   `acme tokens revoke <old-id>`

   Do this only after step 4 is good. Keep the old token till then. If you take it away before, the webhook will stop working.
