require "fiddle/import"
require "json"
require "rbconfig"

module Rusmorph
  class Error < StandardError
    attr_reader :kind, :reason

    def initialize(message)
      kind, separator, detail = message.partition("\n")
      @kind, @reason = (separator.empty? ? "InvalidInput" : kind).split(".", 2)
      super(separator.empty? ? message : detail)
    end
  end

  class InitializationError < Error; end

  module Native
    extend Fiddle::Importer

    NATIVE_UINT_FORMAT = "J".freeze
    private_constant :NATIVE_UINT_FORMAT

    host_os = RbConfig::CONFIG.fetch("host_os")
    filename = case host_os
               when /darwin/ then "librusmorph_bindings.dylib"
               when /mingw/ then "rusmorph_bindings.dll"
               when /linux/ then "librusmorph_bindings.so"
               else raise LoadError, "rusmorph не поддерживает платформу #{host_os}"
               end
    library_dir = File.expand_path("../../../target/release", __dir__)

    begin
      dlload(File.join(library_dir, filename))
    rescue Fiddle::DLError => error
      raise unless host_os.include?("linux")
      raise LoadError, "не удалось загрузить #{filename}: #{error.message}"
    end

    extern "void* rm_analyzer_new(void*)"
    extern "void rm_analyzer_free(void*)"
    extern "void* rm_parse(void*, const char*, void*, void*)"
    extern "void rm_readings_free(void*)"
    extern "void* rm_reading(void*, size_t, const char*, void*)"
    extern "void* rm_derive(void*, size_t, const char*, const char*, void*, void*)"
    extern "char rm_word_is_known(void*, const char*, void*)"
    extern "void* rm_words(void*, const char*, const char*, const char*, void*)"
    extern "void* rm_parse_fio(void*, const char*, const char*, void*)"
    extern "void* rm_inflect_fio(void*, const char*, const char*, void*)"
    extern "void* rm_fio(void*, const char*, const char*, void*)"
    extern "void rm_fio_free(void*)"
    extern "void* rm_grammemes(void*)"
    extern "void* rm_notice_kinds(void*)"
    extern "void rm_string_free(void*)"

    def self.utf8(text)
      text = text.encode(Encoding::UTF_8)
      raise Error, "строка содержит нулевой символ (NUL)" if text.include?("\0")
      text
    end

    def self.call(function, *args)
      error_buffer = [0].pack(NATIVE_UINT_FORMAT)
      result = public_send(function, *args, error_buffer)
      address = error_buffer.unpack1(NATIVE_UINT_FORMAT)
      return result if address.zero?

      message = take_text(Fiddle::Pointer.new(address))
      raise InitializationError, message if message.start_with?("Initialization\n")
      raise Error, message
    end

    def self.take_text(pointer)
      pointer.to_s.force_encoding(Encoding::UTF_8)
    ensure
      rm_string_free(pointer)
    end

    def self.call_json(function, *args)
      JSON.parse(take_text(call(function, *args)))
    end

    def self.owned(pointer, destructor)
      Fiddle::Pointer.new(pointer.to_i, 0, self[destructor].to_i)
    end

    def self.readings(function, *args)
      count_buffer = [0].pack(NATIVE_UINT_FORMAT)
      handle = owned(call(function, *args, count_buffer), "rm_readings_free")
      [handle, count_buffer.unpack1(NATIVE_UINT_FORMAT)]
    end

    def self.analyzer
      owned(call(:rm_analyzer_new), "rm_analyzer_free")
    end

    def self.parse(handle, word)
      readings(:rm_parse, handle, utf8(word))
    end

    def self.reading(handle, index, attribute)
      take_text(call(:rm_reading, handle, index, attribute))
    end

    def self.tag(handle, index)
      call_json(:rm_reading, handle, index, "tag")
    end

    def self.derive(handle, index, operation, argument)
      readings(:rm_derive, handle, index, operation, utf8(argument))
    end

    def self.word_is_known(handle, word)
      call(:rm_word_is_known, handle, utf8(word)) != 0
    end

    def self.words(handle, operation, word, options = nil)
      encoded_options = options.nil? ? "" : JSON.generate(options)
      call_json(:rm_words, handle, operation, utf8(word), encoded_options)
    end

    def self.parse_fio(handle, source, gender)
      owned(call(:rm_parse_fio, handle, JSON.generate(source), utf8(gender)), "rm_fio_free")
    end

    def self.inflect_fio(handle, source, gender)
      call_json(:rm_inflect_fio, handle, JSON.generate(source), utf8(gender))
    end

    def self.fio(handle, operation, argument)
      call_json(:rm_fio, handle, operation, utf8(argument))
    end

    def self.grammemes
      call_json(:rm_grammemes)
    end

    def self.notice_kinds
      call_json(:rm_notice_kinds)
    end
  end
  private_constant :Native
end
