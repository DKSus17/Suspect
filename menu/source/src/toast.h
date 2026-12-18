// Bogdy Menu - corner notifications (our own cards instead of ViceHook's showNotification).
#pragma once
namespace toast {
void push(const char* utf8);  // any thread
void draw(float dt);          // every script frame
}  // namespace toast
