# 1.4.2

## Darner starts again, playtime counts only the game

- Darner (official) starts again. Its new base has no `play` command any more, so PLAY ended with "unrecognized subcommand 'play'". Kira now starts it with `run <game> --console series-x|series-s --execute`. Its picture settings (resolution, DLSS, frame generation) are in its F1 menu in the game, so the Preset field is hidden for Darner.
- The PLAY page of Darner shows the Console selection (Xbox Series X or S). Before, Kira passed a saved console that could not be changed there.
- A build with its own launcher, like vodka, counts only the time its game runs. Before, every minute the launcher was open counted as playtime. The session starts when the game program appears and ends when it is gone; time in the launcher's menu and a game under one minute add nothing. Sessions saved earlier stay as they are.
