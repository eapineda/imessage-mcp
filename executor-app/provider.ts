import { defineProvider, object, string, secrets, oauth2 } from "apps"

export const provider = defineProvider({
  name: "Apple Messages v2",
  auth: {
    apiKey: secrets({ label: "API key", fields: object({ token: string({ minLength: 1 }) }) })
  },
})
