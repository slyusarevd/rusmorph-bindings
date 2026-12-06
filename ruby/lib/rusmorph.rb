require "set"
require_relative "rusmorph/native"

module Rusmorph
  class Case < String
    alias as_str to_s
  end
  class Gender < String
    alias as_str to_s
  end
  class PartKind < String; end
  class Method < String; end
  class Category < String; end
  class LimitError < String; end

  {
    Case => %w[Nomn Gent Datv Accs Ablt Loct],
    Gender => %w[Male Female Unknown],
    PartKind => %w[FirstName Surname Patronymic],
    LimitError => %w[WordTooLong WorkLimitExceeded ResultLimitExceeded],
    Method => %w[
      Dictionary KnownPrefix UnknownPrefix KnownSuffix Hyphenated HyphenParticle
      HyphenAdverb Initials Number Punctuation Roman Latin Unknown
    ]
  }.each do |type, variants|
    lowercase = type == Case || type == Gender
    variants.each do |name|
      value = lowercase ? name.downcase : name
      type.const_set(name, type.new(value).freeze)
    end
  end
  Case::ALL = [Case::Nomn, Case::Gent, Case::Datv, Case::Accs, Case::Ablt, Case::Loct].freeze

  class Grammeme < String
    attr_reader :category

    def initialize(code, category)
      super(code)
      @category = category&.freeze
      freeze
    end

    alias name to_s

    INDEX = Native.grammemes.each_with_object({}) do |(variant, code, category), result|
      Category.const_set(category, category.freeze) if category && !Category.const_defined?(category, false)
      result[code] = const_set(variant, new(code, category))
    end.freeze
    ALL = INDEX.values.freeze

    def self.from_name(name)
      INDEX[name]
    end
  end

  class GrammemeSet
    include Enumerable

    def initialize(codes = [])
      @values = codes.map { |code| Grammeme::INDEX.fetch(code) }.to_set.freeze
    end

    def self.single(grammeme)
      new([grammeme])
    end

    def contains(grammeme)
      @values.include?(grammeme)
    end

    def each(&block)
      iter.each(&block)
    end

    def iter
      Grammeme::ALL.select { |grammeme| contains(grammeme) }
    end

    def of_category(category)
      Grammeme::ALL.find { |grammeme| contains(grammeme) && grammeme.category == category }
    end

    def contains_all(other)
      other.all? { |grammeme| contains(grammeme) }
    end

    def intersects(other)
      other.any? { |grammeme| contains(grammeme) }
    end

    def with_grammeme(grammeme)
      union([grammeme])
    end

    def without(grammeme)
      difference([grammeme])
    end

    def union(other)
      GrammemeSet.new(@values | other)
    end

    def intersection(other)
      GrammemeSet.new(@values & other)
    end

    def difference(other)
      GrammemeSet.new(@values - other)
    end

    def len
      @values.size
    end

    def is_empty
      @values.empty?
    end

    def ==(other)
      other.is_a?(GrammemeSet) && len == other.len && contains_all(other)
    end

    EMPTY = new.freeze
  end

  class Tag
    attr_reader :as_str, :grammemes, :pos, :gender, :grammatical_number, :case, :person, :tense

    def initialize(text, codes, features)
      @as_str = text
      @grammemes = GrammemeSet.new(codes)
      @pos, @gender, @grammatical_number, @case, @person, @tense = features.map { |code| Grammeme.from_name(code) }
    end

    def contains(grammeme)
      grammemes.contains(grammeme)
    end

    def contains_all(other)
      grammemes.contains_all(other)
    end
  end

  Cases = Struct.new(:nominative, :genitive, :dative, :accusative, :instrumental, :prepositional) do
    def get(code)
      index = Case::ALL.index(code)
      raise ArgumentError, "неизвестный падеж" unless index
      self[index]
    end
  end
  WordVariant = Struct.new(:normal_form, :forms, :is_known)
  WordForms = Struct.new(:singular, :plural)
  Part = Struct.new(:kind, :text)
  NoticeKind = Struct.new(:code, :message)
  Native.notice_kinds.each do |name, code, message|
    NoticeKind.const_set(name, NoticeKind.new(code.freeze, message.freeze).freeze)
  end
  Notice = Struct.new(:kind, :fragment, :alternatives)
  FioForm = Struct.new(:value, :notices)
  FioForms = Struct.new(:forms, :gender, :parts)
  SuggestOptions = Struct.new(:max_distance, :limit, keyword_init: true)

  class FioInput
    attr_reader :source, :gender

    def initialize(source, gender = "unknown".freeze)
      @source, @gender = source, gender
    end

    def self.parts(parts)
      new(parts)
    end

    def with_gender(gender)
      FioInput.new(source, gender)
    end
  end

  module Convert
    def self.readings(handle, count)
      Array.new(count) { |index| Parse.send(:new, handle, index) }
    end

    def self.fio_source_and_gender(value)
      return [value, Gender::Unknown] if value.is_a?(String)
      source = value.source
      source = source.map(&:to_a) unless source.is_a?(String)
      [source, value.gender]
    end

    def self.notices(rows)
      rows.map { |kind, fragment, alternatives| Notice.new(NoticeKind.new(*kind), fragment, alternatives) }
    end

    def self.fio_form(row)
      value, notice_rows = row
      FioForm.new(value, notices(notice_rows))
    end

    def self.fio_forms(row)
      forms, gender, parts = row
      cases = Cases.new(*forms.map { |case_form| fio_form(case_form) })
      FioForms.new(cases, Gender.new(gender), parts.map { |part| Part.new(*part) })
    end
  end

  private_constant :Convert

  class FioParse
    private_class_method :new, :allocate

    def initialize(handle)
      @handle = handle
    end

    def parts
      get("parts").map { |part| Part.new(*part) }
    end

    def gender
      Gender.new(get("gender"))
    end

    def notices
      Convert.notices(get("notices"))
    end

    def inflect(code)
      Convert.fio_form(get("inflect", code))
    end

    def all_cases
      Convert.fio_forms(get("all_cases"))
    end

    private
    def get(operation, argument = "")
      Native.fio(@handle, operation, argument)
    end
  end

  class Parse
    UINT64_RANGE = (0...2**64).freeze
    private_constant :UINT64_RANGE
    private_class_method :new, :allocate

    def initialize(handle, index)
      @handle, @index = handle, index
    end

    def method(*args)
      return super unless args.empty?
      Method.new(get("method"))
    end

    def word
      get("word")
    end

    def normal_form
      get("normal_form")
    end

    def score
      Float(get("score"))
    end

    def is_known
      get("is_known") == "1"
    end

    def tag
      Tag.new(*Native.tag(@handle, @index))
    end

    def normalized
      forms("normalized").first
    end

    def lexeme
      forms("lexeme")
    end

    def inflect(grammemes)
      raise TypeError, "ожидается коллекция кодов граммем" unless grammemes.respond_to?(:each)
      codes = grammemes.to_a
      codes.each do |code|
        next if Grammeme.from_name(code)
        raise Error, "InvalidInput\nнеизвестный код граммемы: #{code.to_s.encode(Encoding::UTF_8)}"
      end
      forms("inflect", codes.join(" ")).first
    end

    def make_agree_with_number(number)
      raise Error, "ожидается целое число от 0 до 18446744073709551615" unless number.is_a?(Integer) && UINT64_RANGE.cover?(number)
      forms("make_agree_with_number", number.to_s).first
    end

    private
    def get(attribute)
      Native.reading(@handle, @index, attribute)
    end

    def forms(operation, argument = "")
      Convert.readings(*Native.derive(@handle, @index, operation, argument))
    end
  end

  class MorphAnalyzer
    def initialize
      @handle = Native.analyzer
    end

    def parse(word)
      Convert.readings(*Native.parse(@handle, word))
    end

    def word_is_known(word)
      Native.word_is_known(@handle, word)
    end

    def normal_forms(word)
      Native.words(@handle, "normal_forms", word)
    end

    def suggest(word)
      Native.words(@handle, "suggest", word)
    end

    def suggest_with_options(word, options)
      Native.words(@handle, "suggest_with_options", word, options.to_a)
    end

    def inflect_word(word)
      variants_by_number = Native.words(@handle, "inflect_word", word).map do |variants|
        variants.map do |normal_form, case_forms, is_known|
          WordVariant.new(normal_form, Cases.new(*case_forms), is_known)
        end
      end
      WordForms.new(*variants_by_number)
    end

    def parse_fio(value)
      FioParse.send(:new, Native.parse_fio(@handle, *Convert.fio_source_and_gender(value)))
    end

    def inflect_fio(value)
      Convert.fio_forms(Native.inflect_fio(@handle, *Convert.fio_source_and_gender(value)))
    end
  end
  Analyzer = MorphAnalyzer

  def self.analyzer
    MorphAnalyzer.new
  end
end
