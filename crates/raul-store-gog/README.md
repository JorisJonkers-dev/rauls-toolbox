# raul-store-gog

Signs in to GOG and asks which games an account owns, behind the trait `GameStore` of [`raul-store`](../raul-store/).

It uses the sign-in page of GOG's own client, as the public [description of the interface](https://gogapidocs.readthedocs.io/) gives it: the player signs in in a browser and pastes the address of the page that comes after it. It has the numbers of New Vegas and Fallout 3 at GOG.

The tests ask a made-up server on this machine, through the same `curl` program that a player's Raul uses. No test and nobody who wrote this has asked GOG itself.
