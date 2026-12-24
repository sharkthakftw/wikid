## new feature(s)
### text highlighting: [62323a7](https://github.com/sharkthakftw/wikid/commit/62323a7d0022d83b8c6bec3d49ec55927ef2cebf)
- `h` to highlight selected text
- `} / {` to jump between highlights
- `"` opens the highlights modal
- `y` to copy as markdown, `Y` to copy article url (in the modal)
- saved in `highlights.json`
- config option `reader.highlight_color`: [23a2f35](https://github.com/sharkthakftw/wikid/commit/23a2f358df5f3df5f9781acbcd49b82b7e942765)
### visual mode: [b061fb9](https://github.com/sharkthakftw/wikid/commit/b061fb922ecb34b946b7428a3a76e42a117117b5)
- `V` to toggle
- `h/j/k/l/w/b/0/$` to move
- `v` to start selecting, `y` to copy as markdown
- `enter` to highlight selected text
- `d` to define word under cursor [06c8e37](https://github.com/sharkthakftw/wikid/commit/06c8e37e988a589d1ed23a82668a5529372726a5)
## bug fix(es)
- disable marks on non-article pages: [c80674e](https://github.com/sharkthakftw/wikid/commit/c80674e79a80ed0a2a6cc34510585a6588205435)
- fix wrong row recent articles row calculation: [779ecc5](https://github.com/sharkthakftw/wikid/commit/779ecc56ddccd05143c856f82f3bd081e828877e)
- improved scrolling on categories modal: [065bfa4](https://github.com/sharkthakftw/wikid/commit/065bfa491b07fed58cb8d7b154c653b9cef5c488)
- keep keybinds out of semantic hints: [17](https://github.com/sharkthakftw/wikid/pull/17)
