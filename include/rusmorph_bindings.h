#ifndef RUSMORPH_BINDINGS_H
#define RUSMORPH_BINDINGS_H

#include <stddef.h>
#include <stdbool.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct RmAnalyzer RmAnalyzer;
typedef struct RmReadings RmReadings;
typedef struct RmFio RmFio;

RmAnalyzer *rm_analyzer_new(char **error);
void rm_analyzer_free(RmAnalyzer *analyzer);
RmReadings *rm_parse(const RmAnalyzer *analyzer, const char *word, size_t *count, char **error);
RmReadings *rm_derive(
    const RmReadings *readings, size_t index,
    const char *method, const char *argument,
    size_t *count, char **error
);
char *rm_reading(const RmReadings *readings, size_t index, const char *attribute, char **error);
void rm_readings_free(RmReadings *readings);

bool rm_word_is_known(const RmAnalyzer *analyzer, const char *word, char **error);
char *rm_words(const RmAnalyzer *analyzer, const char *method, const char *word, const char *options, char **error);

RmFio *rm_parse_fio(const RmAnalyzer *analyzer, const char *source, const char *gender, char **error);
char *rm_inflect_fio(const RmAnalyzer *analyzer, const char *source, const char *gender, char **error);
char *rm_fio(const RmFio *fio, const char *method, const char *argument, char **error);
void rm_fio_free(RmFio *fio);

char *rm_grammemes(char **error);
char *rm_notice_kinds(char **error);
void rm_string_free(char *text);

#ifdef __cplusplus
}
#endif
#endif
