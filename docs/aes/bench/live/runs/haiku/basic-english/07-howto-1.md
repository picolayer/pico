This takes about 5 minutes. Do the steps in this order.

1. Make a new token:
`acme tokens create --env staging --name webhook`
Keep the new token for step 2.

2. Put the new token in the secret store:
`aws secretsmanager put-secret-value --secret-id staging/webhook-token --secret-string <new-token>`

3. Make the webhook pods go again, so they get the new token:
`kubectl rollout restart deploy/webhook -n staging`
It may take 1 to 2 minutes for the pods to come back.

4. See if the webhook is well:
`curl -fsS https://staging.example.com/webhook/health`
You will see 200 as the answer. If you do not get 200, do not go on. If you take away the old token now, the webhook will stop working.

5. Only when step 4 gives 200, take away the old token:
`acme tokens revoke <old-id>`
