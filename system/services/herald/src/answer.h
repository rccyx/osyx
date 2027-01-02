#ifndef HERALD_ANSWER_H
#define HERALD_ANSWER_H

struct herald;

// does what one line from the window asks for. one that makes no sense is
// reported and changes nothing
void answer(struct herald* herald, const char* line);
#endif
