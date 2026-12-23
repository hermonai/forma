# A tour of the window

The quickest way to learn the window is to build something in it. This page walks you through a
first part, a plate with a hole and rounded edges, and introduces each part of the window as you
need it. It takes about five minutes.

## The window at a glance
[Upstream demonstration · window](https://github.com/tangency-labs/solidcraft/blob/8e6f263d7b086595e72bc1db0c9b8f4efe366680/docs/book/src/media/ui-tour/window.png)


1. **Title bar**: the File menu, undo and redo, and a tab for each open design.
2. **Toolbar**: the commands, grouped into tabs such as Model and Sketch.
3. **Browser**: everything in your design as a tree; the eye on a row shows or hides it.
4. **Viewport**: the model. Click to select; right-click for a menu.
5. **Axis view**: which way the model faces; click an axis tip to look along it.
6. **Navigation bar**: buttons for the view, among them Home and the View menu.
7. **Timeline** (History): every step of the design, in order.
8. **Command search**: press **S** and type a command's name.

## Moving around the view

Drag with the right mouse button to orbit (turn the model), drag with the middle button to pan
(slide it), and turn the wheel to zoom in or out at the pointer. The house above the axis view
takes you back to the Home view.
[Upstream demonstration · navigate](https://github.com/tangency-labs/solidcraft/blob/8e6f263d7b086595e72bc1db0c9b8f4efe366680/docs/book/src/media/ui-tour/navigate.mp4)

If you are used to another CAD application, you can switch to mouse buttons that work like it in
**Preferences › Navigation › Mouse mapping**.

## Build your first part

**1. Start a design.** On the start page, click the tile for a new design in millimetres. A new tab
opens in the **title bar** at the top of the window.

**2. Start a sketch.** A part starts as a flat drawing. In the **toolbar**, on the **Model** tab,
click **New Sketch**. The three origin planes light up as the pointer passes over them; click the
flat one (Top). The view turns to face it, and the toolbar switches to the **Sketch** tab.

**3. Draw the plate.** Click **Rectangle**, then click the origin (where the coloured axes meet)
for the first corner. Type **60**, press **Tab**, type **40**, and click to place it.

**4. Draw the hole.** Click **Circle**, click a centre inside the rectangle, type **12** for the
diameter and click. Press **Esc** to put the tool away. Each value you typed is now a dimension
on the sketch.
[Upstream demonstration · walk draw](https://github.com/tangency-labs/solidcraft/blob/8e6f263d7b086595e72bc1db0c9b8f4efe366680/docs/book/src/media/ui-tour/walk-draw.png)


**5. Finish the sketch.** Click **Finish Sketch**, at the right end of the toolbar or in the panel
on the right. Two things appear: **Sketch1** in the **browser** on the left, and its icon in the
**timeline** along the bottom. Drag with the right mouse button to look at the sketch from an
angle.

**6. Extrude.** On the **Model** tab, click **Extrude**, then click inside the rectangle, away from
the circle. The **dialog** for Extrude opens on the right, and the **viewport** shows a preview of
the result. Type **12** for the distance and press **Enter**. The circle becomes a hole through
the plate.
[Upstream demonstration · walk extrude](https://github.com/tangency-labs/solidcraft/blob/8e6f263d7b086595e72bc1db0c9b8f4efe366680/docs/book/src/media/ui-tour/walk-extrude.png)


**7. Round the edges.** Click **Fillet**, then click the four edges around the top of the plate.
Each one lights up as you pick it. Type **3** for the radius and press **Enter**.
[Upstream demonstration · walk fillet](https://github.com/tangency-labs/solidcraft/blob/8e6f263d7b086595e72bc1db0c9b8f4efe366680/docs/book/src/media/ui-tour/walk-fillet.png)


That's the part. The browser now lists **Body1**, and the timeline shows the three steps that made
it: Sketch1, Extrude1 and Fillet1.
[Upstream demonstration · walk done](https://github.com/tangency-labs/solidcraft/blob/8e6f263d7b086595e72bc1db0c9b8f4efe366680/docs/book/src/media/ui-tour/walk-done.png)


**8. Change it.** In the timeline, double-click the second icon (Extrude1). Its dialog opens again
with the values you gave it. Type **20** and click **OK**. The plate gets thicker, and the fillet
is built again on the new shape. Every step in the timeline stays editable like this.
[Upstream demonstration · walk edit](https://github.com/tangency-labs/solidcraft/blob/8e6f263d7b086595e72bc1db0c9b8f4efe366680/docs/book/src/media/ui-tour/walk-edit.png)


**9. Save.** Choose **File › Save** and give the design a name. Designs are saved as `.sc`
files.

## A few more things worth knowing

- **Undo** is in the title bar, next to the File menu.
- **Command search**: press **S** anywhere and type part of a command's name, such as "fillet",
  then press Enter. It is often quicker than finding the button.
- **To pick something hidden behind something else**, hold the left button still for half a
  second, or right-click and choose **Select Other…**.
- **Messages** from commands show for a few seconds at the bottom left of the view. Click there,
  or choose **Help › Messages…**, to read them all again.
- **File › Preferences** holds the theme, the units of new designs, the mouse preset and autosave.
  **Help › Keyboard Shortcuts** lists every key.

## Next

- [Sketching and constraints](sketching.md): pin the hole's position with dimensions, and the
  other sketch tools.
- [Solid features](features.md): Extrude, Shell, Fillet, Hole, Pattern and the rest.
- [Window and layout reference](window-reference.md): every preference that changes a part of
  the window, the gestures for each mouse preset, colour themes and settings profiles.
