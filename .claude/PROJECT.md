# Project Explanation

This project aims to provide a mock for a desktop UI client for an embedded prototype, which is a smart knob. A Smart Knob is a haptic device with a display in the middle and a motor and a rotary encoder of some sort. The Smart Knob may be turned like and the rotary encoder publishes position and turn angle to the computer it is attached to and draws power from. The Display may show dynamic content. The Motor may be used to implement a dynamic locking mechanism to "snap to a position" (e.g.). The UI application is used to select a profile and to handle Integration with the PC. A profile is an integration with a PC capability, e.g. turning the volume up and down or turning diplay brightness. The motor receives feedback from the PC, when a state of the current profile updates. The Smart Knob can show stuff on the display. In our case, the prototype will house an ESP32 Devboard and is connected via USB-C to the host PC.

A lot of aspects are still uncertain, some of them including:
- wether the screen on the ESP Display is rendered locally or externally on the PC
- wether ESP and PC communicate via UART or USB
- wether ESP-IDF or Arduino is used
- what exact parts are on the prototype

Most of these things should not be of concern here, as this Concept should provide a basic UI application with a simple mock backend with the aims of
- showing what the design of the user interface may look like
- envisioning the UX beforehand
- possibly deriving design decisions for the future software architecture to keep the profiles extensible

The "Mock Backend" is only an abstraction and we are unsure of what the data sent by the ESP looks like and what we may work with. For this prototype, assume the ESP sends
- current position of the motor in radians
- target position of the motor in radians
- a healtcheck ping
and the PC sends
- expected position of the motor in radians
- list of positions of lock points in radians
- wether the selected profile has updated

In `../drawing.drawio.png`, you will see some inspiration for the screens and User interactions i have in mind. If you have any more questions, i will try to answer them best as possible currently. If not, continue building the mock.

## Technologies

Use Tauri with Svelte for the application. If you find user data that should be persisted, use diesel ORM with SQLite. If you have questions regarding technologies, ask them, otherwise continue building.

## Tools

You may write, refactor, build, commit and typecheck code for errors. You may write tests and mock functionality if need be. If you require more cargo dependencies, you may download them. If you require any other external tools, as to e.g. visualize a website or so, ask me first. You may run NPM commands and you may prompt feedback to design e.g. and then implement them. If you have questions regarding tools or need more capabilities, ask them, otherwise continue building.
