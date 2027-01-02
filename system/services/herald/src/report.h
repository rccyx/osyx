#ifndef HERALD_REPORT_H
#define HERALD_REPORT_H

// prints a negative errno to the journal, anything else is silent
void report(const char* operation, int rc);
#endif
