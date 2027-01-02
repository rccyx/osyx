#include "desktop.h"

#include "check.h"

#include <errno.h>
#include <fcntl.h>
#include <poll.h>
#include <signal.h>
#include <stdlib.h>
#include <string.h>
#include <sys/prctl.h>
#include <sys/stat.h>
#include <sys/wait.h>
#include <unistd.h>

#define NOTIFICATIONS "org.freedesktop.Notifications"
#define NOTIFICATIONS_PATH "/org/freedesktop/Notifications"
#define HERALD "org.osyx.Herald"
#define HERALD_PATH "/org/osyx/Herald"
#define FOLDER "HERALD_TEST_FOLDER"

enum
{
  STEP_MS = 10,
  PATIENCE_MS = 5000
};

static char* inside_(const char* folder, const char* name)
{
  char* path = NULL;
  check(asprintf(&path, "%s/%s", folder, name) > 0);
  return path;
}

static int open_in_(const char* folder, const char* name)
{
  char* path = inside_(folder, name);
  const int fd = open(path, O_RDWR | O_CREAT | O_APPEND | O_CLOEXEC, 0600);
  free(path);
  check(fd >= 0);
  return fd;
}

static void pass_on_(int from, int to)
{
  char bytes[4096];
  const ssize_t got = read(from, bytes, sizeof(bytes));
  if (got <= 0)
    _exit(EXIT_SUCCESS);
  if (got >= 3 && !strncmp(bytes, "die", 3))
    _exit(EXIT_FAILURE);
  if (write(to, bytes, (size_t)got) != got)
    _exit(EXIT_FAILURE);
}

void become_window(void)
{
  const char* folder = getenv(FOLDER);
  if (!folder)
    return;
  const int seen = open_in_(folder, "seen");
  dprintf(seen, "started\n");
  struct pollfd inputs[] = {{.fd = STDIN_FILENO, .events = POLLIN},
                            {.fd = open_in_(folder, "say"), .events = POLLIN}};
  while (poll(inputs, 2, -1) > 0) {
    if (inputs[0].revents)
      pass_on_(STDIN_FILENO, seen);
    if (inputs[1].revents)
      pass_on_(inputs[1].fd, STDIN_FILENO);
  }
  _exit(EXIT_FAILURE);
}

static bool owned_(void)
{
  sd_bus* bus = NULL;
  check(sd_bus_open_user(&bus) >= 0);
  sd_bus_message* reply = NULL;
  // asking the bus itself never starts a daemon that's installed here
  check(sd_bus_call_method(bus, "org.freedesktop.DBus", "/org/freedesktop/DBus",
                           "org.freedesktop.DBus", "NameHasOwner", NULL, &reply,
                           "s", NOTIFICATIONS) >= 0);
  int owned = 0;
  check(sd_bus_message_read(reply, "b", &owned) > 0);
  sd_bus_message_unref(reply);
  sd_bus_flush_close_unref(bus);
  return owned != 0;
}

static void wait_owned_(bool owned)
{
  for (int waited = 0; owned_() != owned; waited += STEP_MS) {
    check(waited < PATIENCE_MS);
    usleep(STEP_MS * 1000);
  }
}

struct desktop open_desktop(char* herald)
{
  struct desktop desktop = {.folder = "/tmp/herald-desktop-XXXXXX",
                            .herald = herald};
  check(mkdtemp(desktop.folder));
  char* path = inside_(desktop.folder, "say");
  check(mkfifo(path, 0600) == 0);
  free(path);
  desktop.say = open_in_(desktop.folder, "say");
  path = inside_(desktop.folder, "osyx");
  check(mkdir(path, 0700) == 0);
  free(path);
  close(open_in_(desktop.folder, "seen"));
  start_herald(&desktop);
  return desktop;
}

static void run_herald_(const struct desktop* desktop)
{
  char self[4096] = {0};
  check(readlink("/proc/self/exe", self, sizeof(self) - 1) > 0);
  // a failed check must not leave it running
  check(prctl(PR_SET_PDEATHSIG, SIGKILL) == 0);
  check(setenv(FOLDER, desktop->folder, 1) == 0);
  check(setenv("STATE_DIRECTORY", desktop->folder, 1) == 0);
  check(setenv("RUNTIME_DIRECTORY", desktop->folder, 1) == 0);
  check(setenv("HERALD_WINDOW", self, 1) == 0);
  check(setenv("XDG_CONFIG_HOME", desktop->folder, 1) == 0);
  execl(desktop->herald, desktop->herald, (char*)NULL);
  _exit(EXIT_FAILURE);
}

void start_herald(struct desktop* desktop)
{
  desktop->pid = fork();
  check(desktop->pid >= 0);
  if (!desktop->pid)
    run_herald_(desktop);
  wait_owned_(true);
  check(told(desktop, "started"));
}

void stop_herald(struct desktop* desktop)
{
  check(kill(desktop->pid, SIGTERM) == 0);
  int status;
  check(waitpid(desktop->pid, &status, 0) == desktop->pid);
  check(WIFEXITED(status) && WEXITSTATUS(status) == EXIT_SUCCESS);
  wait_owned_(false);
}

void close_desktop(struct desktop* desktop)
{
  stop_herald(desktop);
  close(desktop->say);
  const char* names[] = {"say", "seen", "history.db", "osyx/system.toml"};
  for (size_t i = 0; i < sizeof(names) / sizeof(*names); i++) {
    char* path = inside_(desktop->folder, names[i]);
    check(unlink(path) == 0 || errno == ENOENT);
    free(path);
  }
  char* config = inside_(desktop->folder, "osyx");
  check(rmdir(config) == 0);
  free(config);
  // a picture or a database file that stayed behind fails here
  check(rmdir(desktop->folder) == 0);
}

void say(const struct desktop* desktop, const char* line)
{
  check(dprintf(desktop->say, "%s\n", line) > 0);
}

struct contents
{
  char* bytes;
  size_t size;
};

static struct contents contents_(const struct desktop* desktop,
                                 const char* name)
{
  char* path = inside_(desktop->folder, name);
  const int fd = open(path, O_RDONLY | O_CLOEXEC);
  free(path);
  if (fd < 0) {
    check(errno == ENOENT);
    return (struct contents){0};
  }
  struct stat info;
  check(fstat(fd, &info) == 0);
  struct contents contents = {.size = (size_t)info.st_size};
  contents.bytes = calloc(1, contents.size + 1);
  check(contents.bytes);
  check(pread(fd, contents.bytes, contents.size, 0) == info.st_size);
  close(fd);
  return contents;
}

unsigned times_told(const struct desktop* desktop, const char* text)
{
  char* seen = contents_(desktop, "seen").bytes;
  unsigned times = 0;
  for (const char* at = seen; (at = strstr(at, text)); at++)
    times++;
  free(seen);
  return times;
}

bool told(const struct desktop* desktop, const char* text)
{
  for (int waited = 0; waited < PATIENCE_MS; waited += STEP_MS) {
    if (times_told(desktop, text))
      return true;
    usleep(STEP_MS * 1000);
  }
  return false;
}

bool saved(const struct desktop* desktop, const char* text)
{
  const char* const files[] = {"history.db", "history.db-wal"};
  bool found = false;
  for (size_t i = 0; i < sizeof(files) / sizeof(*files); i++) {
    const struct contents file = contents_(desktop, files[i]);
    found = found ||
            (file.size && memmem(file.bytes, file.size, text, strlen(text)));
    free(file.bytes);
  }
  return found;
}

static int closed_(sd_bus_message* msg, void* data, sd_bus_error* error)
{
  (void)error;
  struct program* program = data;
  return sd_bus_message_read(msg, "uu", &program->closed, &program->reason);
}

static int clicked_(sd_bus_message* msg, void* data, sd_bus_error* error)
{
  (void)error;
  struct program* program = data;
  return sd_bus_message_read(msg, "u", &program->clicked);
}

void open_program(struct program* program)
{
  *program = (struct program){0};
  check(sd_bus_open_user(&program->bus) >= 0);
  check(sd_bus_match_signal(program->bus, NULL, NULL, NOTIFICATIONS_PATH,
                            NOTIFICATIONS, "NotificationClosed", closed_,
                            program) >= 0);
  check(sd_bus_match_signal(program->bus, NULL, NULL, NOTIFICATIONS_PATH,
                            NOTIFICATIONS, "ActionInvoked", clicked_,
                            program) >= 0);
}

void close_program(struct program* program)
{
  program->bus = sd_bus_flush_close_unref(program->bus);
}

uint32_t send_card(const struct program* program, struct sample sample)
{
  sd_bus_message* reply = NULL;
  check(sd_bus_call_method(program->bus, NOTIFICATIONS, NOTIFICATIONS_PATH,
                           NOTIFICATIONS, "Notify", NULL, &reply,
                           "susssasa{sv}i", sample.name, sample.replaces, "",
                           sample.title, sample.body, 2, "default", "Open", 2,
                           "urgency", "y", sample.urgency, "transient", "b",
                           (int)sample.transient, sample.timeout) >= 0);
  uint32_t id = 0;
  check(sd_bus_message_read(reply, "u", &id) > 0 && id);
  sd_bus_message_unref(reply);
  return id;
}

int recall(const struct program* program, uint32_t id)
{
  return sd_bus_call_method(program->bus, NOTIFICATIONS, NOTIFICATIONS_PATH,
                            NOTIFICATIONS, "CloseNotification", NULL, NULL, "u",
                            id);
}

bool heard_close(struct program* program, uint32_t id)
{
  for (int waited = 0; waited < 1000; waited += STEP_MS) {
    int rc;
    while ((rc = sd_bus_process(program->bus, NULL)) > 0)
      if (program->closed == id)
        return true;
    check(rc >= 0);
    check(sd_bus_wait(program->bus, STEP_MS * UINT64_C(1000)) >= 0);
  }
  return false;
}

int set_dnd(const struct program* program, const char* dnd)
{
  return sd_bus_set_property(program->bus, NOTIFICATIONS, HERALD_PATH, HERALD,
                             "DoNotDisturb", NULL, "s", dnd);
}

void configure(const struct desktop* desktop, const char* toml)
{
  const int fd = open_in_(desktop->folder, "osyx/system.toml");
  check(ftruncate(fd, 0) == 0);
  check(dprintf(fd, "%s", toml) >= 0);
  close(fd);
}

void toggle_center(const struct program* program)
{
  check(sd_bus_call_method(program->bus, NOTIFICATIONS, HERALD_PATH, HERALD,
                           "ToggleCenter", NULL, NULL, NULL) >= 0);
}
