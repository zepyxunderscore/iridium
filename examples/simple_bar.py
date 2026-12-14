import iridium
from iridium.types import Panel, Label

iridium.init()

panel = Panel(
    namespace="hello",
    anchor=["left", "top", "right"],
)
panel.set_child(Label("hello world"))
panel.show()

iridium.run()
