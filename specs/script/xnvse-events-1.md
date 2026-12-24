---
topic: xnvse-events-1
system: script
status: draft
---

# xNVSE event handlers: registration, filters, priorities and dispatch

## Scope

How a user-defined function is registered as a handler for a named event, how filters and priorities select and order handlers, how scripts dispatch events of their own, and the functions that list handlers. The event names of the extender itself and their arguments are in xnvse-events-2; user-defined functions are in xnvse-events-3.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, NVSE Event Handling | https://geckwiki.com/index.php?title=NVSE_Event_Handling | 2026-11-21 |
| GECK Wiki, SetEventHandler | https://geckwiki.com/index.php?title=SetEventHandler | 2026-11-21 |
| GECK Wiki, SetEventHandlerAlt | https://geckwiki.com/index.php?title=SetEventHandlerAlt | 2026-11-21 |
| GECK Wiki, RemoveEventHandler | https://geckwiki.com/index.php?title=RemoveEventHandler | 2026-11-21 |
| GECK Wiki, Event Handler Priority System | https://geckwiki.com/index.php?title=Event_Handler_Priority_System | 2026-11-21 |
| GECK Wiki, New xNVSE Event Filtering System | https://geckwiki.com/index.php?title=New_xNVSE_Event_Filtering_System | 2026-11-21 |
| GECK Wiki, DispatchEvent | https://geckwiki.com/index.php?title=DispatchEvent | 2026-11-21 |
| GECK Wiki, DispatchEventAlt | https://geckwiki.com/index.php?title=DispatchEventAlt | 2026-11-21 |
| GECK Wiki, User-Defined Event | https://geckwiki.com/index.php?title=User-Defined_Event | 2026-11-21 |
| GECK Wiki, GetCurrentEventName | https://geckwiki.com/index.php?title=GetCurrentEventName | 2026-11-21 |
| GECK Wiki, GetEventHandlers | https://geckwiki.com/index.php?title=GetEventHandlers | 2026-11-21 |
| GECK Wiki, DumpEventHandlers | https://geckwiki.com/index.php?title=DumpEventHandlers | 2026-11-21 |
| GECK Wiki, IsEventHandlerFirst | https://geckwiki.com/index.php?title=IsEventHandlerFirst | 2026-11-21 |
| GECK Wiki, IsEventHandlerLast | https://geckwiki.com/index.php?title=IsEventHandlerLast | 2026-11-21 |
| GECK Wiki, GetHigherPriorityEventHandlers | https://geckwiki.com/index.php?title=GetHigherPriorityEventHandlers | 2026-11-21 |
| GECK Wiki, GetLowerPriorityEventHandlers | https://geckwiki.com/index.php?title=GetLowerPriorityEventHandlers | 2026-11-21 |
| GECK Wiki, Tutorial: Event Handlers | https://geckwiki.com/index.php?title=Tutorial:_Event_Handlers | 2026-11-21 |

## Claims

**The model of event handlers**

### C1

- claim: Event handling exists since version 4.6 of the extender. A handler is a user-defined function registered for an event name; when the event happens, the extender calls every handler registered for it and passes the event's values as the function's arguments, in the order fixed for that event.
- tag: documented
- source: https://geckwiki.com/index.php?title=NVSE_Event_Handling
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A registered handler is not called when its event happens.

### C2

- claim: Handlers registered with `SetEventHandler` last for the run of the game program. They are not stored in saves and they survive loading another save; a mod registers them once per run.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetEventHandler
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Tutorial:_Event_Handlers (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A handler set with SetEventHandler is gone after a save is loaded in the same run.

### C3

- claim: Every handler registered with `SetEventHandlerAlt` is removed when a save is loaded. The reason given is that array filters live in the save.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetEventHandlerAlt
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=New_xNVSE_Event_Filtering_System (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A handler set with SetEventHandlerAlt still runs after a load without being registered again.

### C4

- claim: A handler for one of the block-type events runs before the game carries out the action, so game functions that report the action's state may not yet answer inside the handler.
- tag: documented
- source: https://geckwiki.com/index.php?title=Tutorial:_Event_Handlers
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Inside an activation handler the game's own action-reference function already returns the activating reference.

### C5

- claim: A handler function must declare the parameters its event passes; the extender reports an error otherwise.
- tag: documented
- source: https://geckwiki.com/index.php?title=Tutorial:_Event_Handlers
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A handler with no parameters registers without complaint for an event with two arguments.

### C6

- claim: For events dispatched with `DispatchEventAlt`, a handler may declare fewer parameters than the event passes.
- tag: documented
- source: https://geckwiki.com/index.php?title=DispatchEventAlt
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A handler with one parameter is not called for a dispatch with three arguments.

### C7

- claim: The same function may be registered several times for one event with different filters; it is then called once for each registration that matches.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetEventHandlerAlt
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A function registered twice with two matching filter sets is called once.

**Registration**

### C8

- claim: `SetEventHandler` takes eventID (string), a function script, up to two optional filter pairs and an optional priority pair, and returns 1 when the handler was registered. It is not called on a reference.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetEventHandler
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C9

- claim: A filter pair is a key, two colons and a value. The key `first` filters the first argument of the event and `second` the second; the older keys `ref` and `object` mean the same.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetEventHandler
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Tutorial:_Event_Handlers (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A handler with a filter under the key ref is called for every first argument.

### C10

- claim: A filter value is a reference, a base form, or a form list. With a form list the handler matches any member, members of nested lists included, and the extender does not detect a list that contains itself.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetEventHandler
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Tutorial:_Event_Handlers (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A handler filtered by a form list is not called for a member of a nested list.

### C11

- claim: An array given as a filter to `SetEventHandler` does not work: the handler then runs as if it had no filter.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetEventHandler
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A handler given an array filter through SetEventHandler is never called.

### C12

- claim: A filter whose value is not a valid form also acts as no filter.
- tag: documented
- source: https://geckwiki.com/index.php?title=Tutorial:_Event_Handlers
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A handler with an empty reference variable as filter is never called.

### C13

- claim: The player as a filter has to be given as the player reference, not as the player's base form.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetEventHandler
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A filter with the player's base form matches events of the player.

### C14

- claim: `SetEventHandlerAlt` takes eventName (string), a function script, up to 16 optional filter pairs and an optional priority pair, and returns 1 on success. It exists since version 6.2.8.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetEventHandlerAlt
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C15

- claim: In `SetEventHandlerAlt` the key of a filter pair is a number: 1 to 15 name the argument to filter by position, and 0 filters the reference the handler is called on.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetEventHandlerAlt
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A filter under the number 2 is compared with the first argument.

### C16

- claim: `RemoveEventHandler` takes eventID (string), a function script, up to two optional filter pairs and an optional priority pair, and returns 1 when one or more handlers were removed, else 0.
- tag: documented
- source: https://geckwiki.com/index.php?title=RemoveEventHandler
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C17

- claim: Without filters, every registration of that function for that event is removed; with one filter, every registration that matches it. Number keys of the newer filter system are accepted too.
- tag: documented
- source: https://geckwiki.com/index.php?title=RemoveEventHandler
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: RemoveEventHandler without filters leaves a filtered registration of the same function in place.

### C18

- claim: Events that belong to the JIP LN plugin, such as the cell-enter event, cannot be registered with `SetEventHandlerAlt` and cannot be given a priority.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetEventHandler
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetEventHandlerAlt (saved 2026-11-21); also read https://geckwiki.com/index.php?title=Event_Handler_Priority_System (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: SetEventHandlerAlt succeeds for the cell-enter event of JIP LN.

**Filters of the newer system**

### C19

- claim: A number filter matches when the dispatched number is equal. For an event defined by a script the filter is taken as a float; an event defined by a plugin may declare the argument as an integer, and a float filter is then rounded down.
- tag: documented
- source: https://geckwiki.com/index.php?title=New_xNVSE_Event_Filtering_System
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A filter of 2.7 on an integer argument of a plugin event matches the value 3.

### C20

- claim: A form filter matches the same form; two empty forms match each other. A dispatched reference is also matched by a filter that is its base form, and a form list as filter matches any member.
- tag: documented
- source: https://geckwiki.com/index.php?title=New_xNVSE_Event_Filtering_System
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A base form filter does not match a dispatched reference of that base form.

### C21

- claim: An argument declared as a base form refuses a reference as its filter with an error.
- tag: documented
- source: https://geckwiki.com/index.php?title=New_xNVSE_Event_Filtering_System
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A reference is accepted as filter for a base form argument.

### C22

- claim: A string filter matches without regard to upper and lower case.
- tag: documented
- source: https://geckwiki.com/index.php?title=New_xNVSE_Event_Filtering_System
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A filter in lower case does not match the same text in upper case.

### C23

- claim: An array filter matches a dispatched array of the same kind and size whose elements are equal. Arrays inside arrays are not supported as filters.
- tag: documented
- source: https://geckwiki.com/index.php?title=New_xNVSE_Event_Filtering_System
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An array filter matches a dispatched array with one element more.

### C24

- claim: A filter may also be an array of alternatives: the argument matches when it matches any element. Keys of a map are ignored. The handler keeps a link to that array, so later changes to the array change the filter.
- tag: documented
- source: https://geckwiki.com/index.php?title=New_xNVSE_Event_Filtering_System
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Adding an element to the array after registration has no effect on which dispatches match.

### C25

- claim: For an event defined by a script no types are declared, so a filter of the wrong type is accepted in silence and never matches as intended.
- tag: documented
- source: https://geckwiki.com/index.php?title=User-Defined_Event
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A string filter on a number argument of a script-defined event is refused at registration.

**Priorities**

### C26

- claim: Since version 6.2.9 each registration has a priority, a whole number given as a pair with the key `priority`. The default is 1. Handlers with a greater number run earlier; handlers of equal priority run in the order they were registered.
- tag: documented
- source: https://geckwiki.com/index.php?title=Event_Handler_Priority_System
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetEventHandler (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Of two handlers, the one with the lower number runs first.

### C27

- claim: Priorities range from -9999 to 9999. The value 0 is not a valid priority for registering and gives an error; in the removing and listing functions 0 means any priority.
- tag: documented
- source: https://geckwiki.com/index.php?title=Event_Handler_Priority_System
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A registration with priority 0 succeeds.

### C28

- claim: The priority pair may stand before or after the filter pairs.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetEventHandler
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=RemoveEventHandler (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A priority pair before the filters is refused.

### C29

- claim: `RemoveEventHandler` with a priority pair removes only registrations of that priority; without one, of every priority.
- tag: documented
- source: https://geckwiki.com/index.php?title=RemoveEventHandler
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: RemoveEventHandler with priority 2 removes a registration of priority 5.

### C30

- claim: The priority system covers only handlers the extender manages itself. Handlers set through the separate handler-setting functions of plugins are outside it.
- tag: documented
- source: https://geckwiki.com/index.php?title=Event_Handler_Priority_System
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A handler set by a plugin's own setter function appears in the priority order.

**Events dispatched by scripts**

### C31

- claim: `DispatchEvent` takes eventID (string), an optional string map and an optional sender string, and calls every handler registered for that name. Each handler receives one argument, a string map.
- tag: documented
- source: https://geckwiki.com/index.php?title=DispatchEvent
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C32

- claim: The map a handler receives holds the event's name under the key `eventName` and the file name of the dispatching mod under `eventSender`. A map given by the dispatcher is passed on with those two keys, and a sender string given by the dispatcher replaces the mod's file name.
- tag: documented
- source: https://geckwiki.com/index.php?title=DispatchEvent
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A handler receives a map without the key eventName.

### C33

- claim: `DispatchEventAlt` takes eventName (string) and up to 15 arguments of any type, may be called on a reference, and returns 1 on success. It calls each registered handler whose filters match the arguments, on that reference. It exists since version 6.2.8.
- tag: documented
- source: https://geckwiki.com/index.php?title=DispatchEventAlt
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C34

- claim: An event name used by a script-defined event is any string; a part of the mod's name in it is advised to keep names apart.
- tag: documented
- source: https://geckwiki.com/index.php?title=User-Defined_Event
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Two mods that dispatch the same name reach separate sets of handlers.

**Asking about handlers**

### C35

- claim: `GetCurrentEventName` takes nothing and returns a string: inside a handler, the name of the event being handled.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCurrentEventName
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C36

- claim: `GetEventHandlers` takes three optional filters, eventNameFilter (string, default empty), handlerFilter (function script, default none) and priorityFilter (integer, default 0), and returns an array of the matching handlers that the extender manages. It exists since version 6.2.9.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetEventHandlers
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C37

- claim: Without an event name the result is a string map from event name to that event's handlers. For one event the handlers come as a map from priority to a list of handlers; with a priority filter the list is returned directly.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetEventHandlers
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With an event name and no priority filter the result is a flat list.

### C38

- claim: One handler is described by a list of two elements. Element 0 is the handler's script, or for a handler inside a plugin a string map with the keys `Plugin` and `Handler`, whose texts may be empty. Element 1 is a string map of the handler's filters.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetEventHandlers
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetHigherPriorityEventHandlers (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Element 1 of a handler's description is its priority.

### C39

- claim: `DumpEventHandlers` takes the same three optional filters and prints the matching handlers, grouped by event and priority, handlers of plugins included. It exists since version 6.2.9.
- tag: documented
- source: https://geckwiki.com/index.php?title=DumpEventHandlers
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C40

- claim: `IsEventHandlerFirst` takes eventName (string), handler (function script), startPriority (integer) and three optional lists to ignore (scripts as a script or form list, plugins as an array, plugin handlers as an array). It returns 1 when no other handler stands in the way of that handler being first and 0 when the handler is not found at that priority. The page states the test as the absence of handlers whose priority is equal or lower, which contradicts the rule that greater numbers run first. It exists since version 6.2.9.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsEventHandlerFirst
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C41

- claim: `IsEventHandlerLast` takes the same arguments and is the counterpart for the last place; its page states the test as the absence of handlers whose priority is equal or higher. It returns 0 when the handler is not found at that priority. It exists since version 6.2.9.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsEventHandlerLast
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C42

- claim: `GetHigherPriorityEventHandlers` takes the same arguments and returns a map from priority to handler description for all handlers of that event with a priority higher than or equal to the given handler's, or an empty array value when the handler is not found there. It exists since version 6.2.9.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetHigherPriorityEventHandlers
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C43

- claim: `GetLowerPriorityEventHandlers` is the same for priorities lower than or equal. It exists since version 6.2.9.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetLowerPriorityEventHandlers
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

## Open questions

- Which reading of IsEventHandlerFirst and IsEventHandlerLast is right: the pages' wording of the two tests is the reverse of what the names and the ordering rule imply. No newer page corrects it: both pages were last edited in June 2023, and the release notes up to 6.4.9, read on 2026-12-24, are silent. The request is [xnvse-event-handler-first-and-last](../observations/xnvse-event-handler-first-and-last.md).
- Whether handlers set with SetEventHandler for script-defined events also survive a load, and whether SetEventHandler since 6.2.8 shares the clearing rule of the newer function when it is given a priority.
- What SetEventHandler returns, and whether anything is registered, when the same function is registered twice with identical filters.
- Whether a handler removed or added while its event is being dispatched takes effect for that dispatch.
- The opcodes of these functions. The reference pages state none.
