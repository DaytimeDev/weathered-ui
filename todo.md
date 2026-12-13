# weathered-ui

_hopefully the name isnt taken_

## The To-Do list for this project, should be updated per commit.

This project aims to make my own UI framework in rust which hopefully will also be cross platform.

### Todo:

- [x] Abstract everything into its own files and folders -> eventually becoming a library
  - [x] Move things into its own files, variables moved with it though (to be reverted)
  - [x] Finish moving files and have everything passed down correctly
- [ ] Begin with some base ui, e.g. Rectanges, which is given to a UI, which then the backend takes and processes
  - [x] Create `Rectangle`
  - [ ] Implement proper position data
  - [ ] Allow parent components exluseively to hold and position children, e.g. `Column` & `Row`
  - [ ] Event Intregration
  - [ ] Consider adding SDF -> For Corner Radius, Circles, other obscure shapes
    - [ ] Signed Distance Functions
      - [x] Rectangle
      - [ ] Rounded Rectangle
      - [ ] Circle
  - [ ] Animation Capabilities
- [ ] Rendering Features
  - [x] Anti-Aliasing
- [ ] Safety Fallbacks
  - [ ] Vertex Limits Management -> May be reachable so don't allow this / warn
- [ ] Convert to proper library / create
  - [ ] Add config stuff
    - [ ] E.g. Make the window with_content_protected, which makes it so you cant screenshot etc
- [ ] Add more to the todo list...
