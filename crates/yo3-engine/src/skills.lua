-- yo3-revival's skills: hidden powers the server gives an NPC (crates/yo3-server/src/npc.rs), loaded into the duel
-- for that player before it starts. No card shows them: they are global effects.
YO3Skill={}

-- The Heart of the Cards: before each of the player's draws, it picks which card of its Deck is on top (one of each
-- name), so it draws the card it needs. The duel bot picks by playing each candidate ahead. Moving a card within the
-- Deck sends no message: the client just sees the draw.
function YO3Skill.HeartOfTheCards(p)
	local e=Effect.GlobalEffect()
	e:SetType(EFFECT_TYPE_FIELD+EFFECT_TYPE_CONTINUOUS)
	e:SetCode(EVENT_PREDRAW)
	e:SetCondition(function()
		return Duel.IsTurnPlayer(p) and Duel.GetDrawCount(p)>0 and Duel.GetFieldGroupCount(p,LOCATION_DECK,0)>1
	end)
	e:SetOperation(function()
		local names=Group.CreateGroup()
		for tc in aux.Next(Duel.GetFieldGroup(p,LOCATION_DECK,0)) do
			if not names:IsExists(Card.IsCode,1,nil,tc:GetCode()) then names:AddCard(tc) end
		end
		Duel.Hint(HINT_SELECTMSG,p,HINTMSG_ATOHAND)
		local tc=names:Select(p,1,1,nil):GetFirst()
		if tc then Duel.MoveToDeckTop(tc) end
	end)
	Duel.RegisterEffect(e,p)
end

-- Destiny Draw (issue #71), the host's option: once per duel, at the start of the player's Draw Phase when they are in
-- danger (below) and one of their Destiny cards (the Destiny tag, `codes`) is left in the Deck, they may draw one of those
-- this turn, at random (the duel's own random number, so copies and recordings replay it). Declined, it is offered again at
-- a later draw while unused. The question says why it comes: the engine's own strings (cards.rs `skill_string`), worded by
-- the server through the connection DLL.
YO3Skill.HINT_DESTINY=0xD0
YO3Skill.DESTINY_LOW=0x7FF00000<<20
YO3Skill.DESTINY_LETHAL=(0x7FF00000<<20)|1
YO3Skill.DESTINY_OUTMATCHED=(0x7FF00000<<20)|5

-- The most battle damage `p` could take from the opponent's next Battle Phase, by what `p` can see: every face-up monster
-- of the opponent attacks once with its present ATK (one in Defense Position can be turned), and `p`'s monsters must be
-- beaten before the rest attack directly. Set cards are never counted: the offer would give them away.
function YO3Skill.BattleThreat(p)
	local attackers,blockers={},{}
	for tc in aux.Next(Duel.GetMatchingGroup(Card.IsFaceup,p,0,LOCATION_MZONE,nil)) do
		if not tc:IsHasEffect(EFFECT_CANNOT_ATTACK) then
			attackers[#attackers+1]={atk=tc:GetAttack(),direct=not tc:IsHasEffect(EFFECT_CANNOT_DIRECT_ATTACK),
				always=tc:IsHasEffect(EFFECT_DIRECT_ATTACK)~=nil}
		end
	end
	for tc in aux.Next(Duel.GetFieldGroup(p,LOCATION_MZONE,0)) do
		local atkpos=tc:IsAttackPos()
		blockers[#blockers+1]={power=atkpos and tc:GetAttack() or tc:GetDefense(),atkpos=atkpos,
			stays=tc:IsHasEffect(EFFECT_INDESTRUCTABLE_BATTLE)~=nil}
	end
	-- Each attacker in turn takes a monster still standing, or the player. `clear`: the direct attacks, which come last,
	-- count only when every monster of the player's was beaten.
	local gone={}
	local function best(i,left,clear)
		if i>#attackers then return (clear and left>0) and -1 or 0 end
		local a=attackers[i]
		local most=-1
		local function take(damage,rest) if rest>=0 and damage+rest>most then most=damage+rest end end
		take((a.always or (clear and a.direct)) and a.atk or 0,best(i+1,left,clear))
		for n,b in ipairs(blockers) do
			if not gone[n] and a.atk>=b.power and (b.atkpos or a.atk>b.power) then
				if not b.stays then gone[n]=true end
				take(b.atkpos and a.atk-b.power or 0,best(i+1,b.stays and left or left-1,clear))
				gone[n]=nil
			end
		end
		return most
	end
	return math.max(best(1,#blockers,true),best(1,#blockers,false))
end

-- Why `p` is in danger, as the question's text, or nil: they could lose next turn; they have 1000 LP or less; or they are
-- outmatched: at most half the LP they `started` with, the opponent at least twice theirs, and the opponent's strongest
-- face-up monster above every monster of theirs.
function YO3Skill.Danger(p,started)
	local lp,theirs=Duel.GetLP(p),Duel.GetLP(1-p)
	if YO3Skill.BattleThreat(p)>=lp then return YO3Skill.DESTINY_LETHAL end
	if lp<=1000 then return YO3Skill.DESTINY_LOW end
	if lp*2>started or theirs<lp*2 then return nil end
	local function strongest(g)
		local most=-1
		for tc in aux.Next(g) do most=math.max(most,tc:GetAttack()) end
		return most
	end
	local foe=strongest(Duel.GetMatchingGroup(Card.IsFaceup,p,0,LOCATION_MZONE,nil))
	if foe>0 and foe>strongest(Duel.GetFieldGroup(p,LOCATION_MZONE,0)) then return YO3Skill.DESTINY_OUTMATCHED end
end

-- In a tag duel it is one duelist's: `waits` for the one whose cards wait outside the duel as it starts (the bench), else
-- the one whose cards are in play. Only at their own turns, from their own cards.
function YO3Skill.DestinyDraw(p,codes,waits)
	local used=false
	local started=0
	-- The cards in play as the duel starts: those of the duelist who doesn't wait. The team's other cards are the bench's.
	local first
	local s=Effect.GlobalEffect()
	s:SetType(EFFECT_TYPE_FIELD+EFFECT_TYPE_CONTINUOUS)
	s:SetCode(EVENT_STARTUP)
	s:SetOperation(function()
		started=Duel.GetLP(p)
		first=Duel.GetFieldGroup(p,0xff,0)
		first:KeepAlive()
	end)
	Duel.RegisterEffect(s,p)
	-- The core swaps a pair's cards as each of their turns starts, but for the duel's first turn (processor.cpp, Turn): the
	-- bench plays the odd turns of the team going second and the even ones of the team going first.
	local function plays()
		if Duel.GetPlayersCount(p)<2 then return not waits end
		return (Duel.GetTurnCount(p)%2==p)==(waits or false)
	end
	local function destined()
		return Duel.GetMatchingGroup(function(c)
			if first and first:IsContains(c)==(waits or false) then return false end
			for _,code in ipairs(codes) do
				if c:GetOriginalCode()==code or c:IsCode(code) then return true end
			end
			return false
		end,p,LOCATION_DECK,0,nil)
	end
	local e=Effect.GlobalEffect()
	e:SetType(EFFECT_TYPE_FIELD+EFFECT_TYPE_CONTINUOUS)
	e:SetCode(EVENT_PREDRAW)
	e:SetCondition(function()
		return not used and Duel.IsTurnPlayer(p) and plays() and Duel.GetDrawCount(p)>0 and #destined()>0
			and YO3Skill.Danger(p,started)~=nil
	end)
	e:SetOperation(function()
		local why,g=YO3Skill.Danger(p,started),destined()
		if not why or #g==0 or not Duel.SelectYesNo(p,why) then return end
		used=true
		local n=Duel.GetRandomNumber(1,#g)
		local tc=g:GetFirst()
		for _=2,n do tc=g:GetNext() end
		-- The Deck was looked through: shuffled (the client plays it), then the card goes on top.
		Duel.ShuffleDeck(p)
		Duel.MoveToDeckTop(tc)
		-- The server shows the draw that follows as Destiny Draw's (yo3-ocg hint::DESTINY). No card in it: both sides get it.
		Duel.Hint(YO3Skill.HINT_DESTINY,p,0)
	end)
	Duel.RegisterEffect(e,p)
end

-- A testing aid (the server's --duel-field, scenario tests): when the duel starts, before the opening hands are drawn,
-- the first card `code` of the player's Deck or Extra Deck goes to `loc` (the core's location bits) in position `pos`.
-- LOCATION_DECK puts it on top of the Deck (the server sends those last first, so they end in the order given: the
-- opening hands are drawn from them); LOCATION_EXTRA leaves an Extra Deck card where it is.
-- The core reports the move as any other, so the client sees the card arrive. A monster put on the field this way was
-- not summoned: effects that count its materials see none, and a Fusion, Synchro or Ritual Monster was never properly
-- summoned, so nothing can Special Summon it from the Graveyard later (summon it in the test instead).
function YO3Skill.Spawn(p,code,loc,pos)
	local e=Effect.GlobalEffect()
	e:SetType(EFFECT_TYPE_FIELD+EFFECT_TYPE_CONTINUOUS)
	e:SetCode(EVENT_STARTUP)
	e:SetOperation(function(e)
		-- By the card's own passcode: an anime version (513000031) answers IsCode to its game card's (its alias) only.
		local tc=Duel.GetFirstMatchingCard(function(c) return c:GetOriginalCode()==code or c:IsCode(code) end,p,LOCATION_DECK+LOCATION_EXTRA,0,nil)
		if tc then
			if loc==LOCATION_EXTRA then
			elseif loc==LOCATION_DECK then Duel.MoveSequence(tc,SEQ_DECKTOP)
			elseif loc==LOCATION_HAND then Duel.SendtoHand(tc,nil,REASON_RULE)
			elseif loc==LOCATION_GRAVE then Duel.SendtoGrave(tc,REASON_RULE)
			elseif loc==LOCATION_REMOVED then Duel.Remove(tc,POS_FACEUP,REASON_RULE)
			elseif loc==LOCATION_SZONE and tc:IsType(TYPE_FIELD) then
				-- A Field Spell goes to the Field Zone, where it applies.
				Duel.MoveToField(tc,p,p,LOCATION_FZONE,pos,true)
			else
				-- The first free zone, so the core asks no one where it goes.
				local zone=0
				for i=0,4 do if Duel.CheckLocation(p,loc,i) then zone=1<<i break end end
				if zone~=0 then Duel.MoveToField(tc,p,p,loc,pos,true,zone) end
			end
		end
		e:Reset()
	end)
	Duel.RegisterEffect(e,p)
end

-- Debug duels (issue #104, the server's `debug-duels` setting): a hidden power of the player's, which the server
-- activates for them when a `!dev` command waits. Its operation asks the player which command to run and with what (a
-- number, a card), and the server answers those questions from the command itself: everything the duel does stays an
-- answer to a question, so the duel bot's copies and the recordings replay it as they replay any duel. It is a
-- continuous FREE_CHAIN effect, which the core lists among the Main and Battle Phase choices (and offers at quieter
-- moments) without a chain: nothing answers it, nothing sees it activate.
--
-- The questions, each after a hint of its skill string (cards.rs `skill_string`): 2 the command (a number: 0 done), 3
-- a card (a card declaration), 4 one digit of a number (base YO3Dev.BASE, the most significant first).
YO3Dev={BASE=200}
YO3Dev.DESC=(0x7FF00000<<20)|2
local DEV_CARD, DEV_DIGIT=(0x7FF00000<<20)|3, (0x7FF00000<<20)|4
local digits={}
for i=0,YO3Dev.BASE-1 do digits[#digits+1]=i end
local function number(p,width)
	local n=0
	for _=1,width do
		Duel.Hint(HINT_SELECTMSG,p,DEV_DIGIT)
		n=n*YO3Dev.BASE+Duel.AnnounceNumber(p,table.unpack(digits))
	end
	return n
end
-- Where `place` and `move` put a card (the second number of those commands).
YO3Dev.HAND, YO3Dev.DECK_TOP, YO3Dev.DECK_BOTTOM, YO3Dev.EXTRA, YO3Dev.GRAVE = 1, 2, 3, 4, 5
YO3Dev.BANISHED, YO3Dev.BANISHED_DOWN, YO3Dev.MZONE, YO3Dev.SZONE, YO3Dev.FZONE = 6, 7, 8, 9, 10
local function put(tc,p,place,pos,zone)
	if place==YO3Dev.HAND then Duel.SendtoHand(tc,p,REASON_RULE)
	elseif place==YO3Dev.DECK_TOP then Duel.SendtoDeck(tc,p,SEQ_DECKTOP,REASON_RULE)
	elseif place==YO3Dev.DECK_BOTTOM then Duel.SendtoDeck(tc,p,SEQ_DECKBOTTOM,REASON_RULE)
	elseif place==YO3Dev.EXTRA then Duel.SendtoDeck(tc,p,SEQ_DECKTOP,REASON_RULE)
	elseif place==YO3Dev.GRAVE then Duel.SendtoGrave(tc,REASON_RULE)
	elseif place==YO3Dev.BANISHED then Duel.Remove(tc,POS_FACEUP,REASON_RULE)
	elseif place==YO3Dev.BANISHED_DOWN then Duel.Remove(tc,POS_FACEDOWN,REASON_RULE)
	elseif place==YO3Dev.FZONE then Duel.MoveToField(tc,p,p,LOCATION_FZONE,pos,true)
	else
		local loc=place==YO3Dev.MZONE and LOCATION_MZONE or LOCATION_SZONE
		local mask=0
		if zone<5 then mask=1<<zone else
			for i=0,4 do if Duel.CheckLocation(p,loc,i) then mask=1<<i break end end
		end
		if mask~=0 and Duel.CheckLocation(p,loc,math.floor(math.log(mask,2)+0.5)) then
			Duel.MoveToField(tc,p,p,loc,pos,true,mask)
		end
	end
end
-- The side's first card with code `code` in `locs` (in that order), its own or of that name (an anime version).
local function find(side,code,locs)
	for _,loc in ipairs(locs) do
		local tc=Duel.GetFirstMatchingCard(function(c) return c:GetOriginalCode()==code or c:IsCode(code) end,side,loc,0,nil)
		if tc then return tc end
	end
	return nil
end
-- How `summon` summons: a Normal Summon or Set (from the hand: the card goes there first; tributes are asked as usual), a
-- Special Summon (an Extra Deck or Ritual Monster's by its own kind, then properly summoned), the same ignoring its
-- summoning conditions, or a Set monster flipped face-up.
YO3Dev.NORMAL, YO3Dev.SET, YO3Dev.SPECIAL, YO3Dev.FREE, YO3Dev.FLIP = 0, 1, 2, 3, 4
local function summon(tc,side,mode,pos)
	if mode==YO3Dev.NORMAL or mode==YO3Dev.SET then
		if not tc:IsLocation(LOCATION_HAND) then Duel.SendtoHand(tc,side,REASON_RULE) end
		if mode==YO3Dev.NORMAL then Duel.Summon(side,tc,true,nil) else Duel.MSet(side,tc,true,nil) end
	elseif mode==YO3Dev.FLIP then
		if tc:IsLocation(LOCATION_MZONE) and tc:IsFacedown() then Duel.ChangePosition(tc,POS_FACEUP_ATTACK) end
	else
		local kind=0
		if tc:IsType(TYPE_FUSION) then kind=SUMMON_TYPE_FUSION
		elseif tc:IsType(TYPE_SYNCHRO) then kind=SUMMON_TYPE_SYNCHRO
		elseif tc:IsType(TYPE_XYZ) then kind=SUMMON_TYPE_XYZ
		elseif tc:IsType(TYPE_RITUAL) and tc:IsType(TYPE_MONSTER) then kind=SUMMON_TYPE_RITUAL end
		local free=mode==YO3Dev.FREE
		-- An Extra Deck or Ritual Monster has no procedure to follow here: its conditions are not checked, its limit is.
		if Duel.SpecialSummon(tc,kind,side,side,free or kind~=0,free,pos)>0 and kind~=0 then tc:CompleteProcedure() end
	end
end
-- The commands (the first number): 0 done; 1 place CARD SIDE PLACE POS ZONE (a new card of that name, the side's own);
-- 2 lp SIDE VALUE (four digits); 3 draw SIDE N; 4 mill SIDE N; 5 summon CARD SIDE MODE POS (the side's card of that
-- name, the hand's first, else a new one); 6 move CARD SIDE PLACE POS ZONE (the side's card of that name, the field's
-- first); 7 clear SIDE (every card on the side's field to the Graveyard). SIDE 0 is the player, 1 the opponent.
YO3Dev.DONE, YO3Dev.PLACE, YO3Dev.LP, YO3Dev.DRAW, YO3Dev.MILL = 0, 1, 2, 3, 4
YO3Dev.SUMMON, YO3Dev.MOVE, YO3Dev.CLEAR = 5, 6, 7
local FROM_HAND={LOCATION_HAND,LOCATION_DECK,LOCATION_EXTRA,LOCATION_GRAVE,LOCATION_REMOVED}
local FROM_FIELD={LOCATION_MZONE,LOCATION_SZONE,LOCATION_HAND,LOCATION_GRAVE,LOCATION_REMOVED,LOCATION_DECK,LOCATION_EXTRA}
function YO3Dev.Enable(p)
	local e=Effect.GlobalEffect()
	e:SetType(EFFECT_TYPE_FIELD+EFFECT_TYPE_CONTINUOUS)
	e:SetCode(EVENT_FREE_CHAIN)
	e:SetProperty(EFFECT_FLAG_UNCOPYABLE+EFFECT_FLAG_CANNOT_DISABLE)
	e:SetDescription(YO3Dev.DESC)
	e:SetCondition(function() return Duel.GetCurrentChain()==0 end)
	e:SetOperation(function()
		while true do
			Duel.Hint(HINT_SELECTMSG,p,YO3Dev.DESC)
			local op=Duel.AnnounceNumber(p,table.unpack(digits))
			if op==YO3Dev.DONE then break end
			if op==YO3Dev.PLACE then
				Duel.Hint(HINT_SELECTMSG,p,DEV_CARD)
				local code=Duel.AnnounceCard(p)
				local side=number(p,1)==0 and p or 1-p
				local place, pos, zone=number(p,1), number(p,1), number(p,1)
				local tc=Duel.CreateToken(side,code)
				put(tc,side,place,pos,zone)
			elseif op==YO3Dev.LP then
				local side=number(p,1)==0 and p or 1-p
				Duel.SetLP(side,number(p,4))
			elseif op==YO3Dev.DRAW then
				local side=number(p,1)==0 and p or 1-p
				Duel.Draw(side,number(p,1),REASON_RULE)
			elseif op==YO3Dev.MILL then
				local side=number(p,1)==0 and p or 1-p
				Duel.DiscardDeck(side,number(p,1),REASON_RULE)
			elseif op==YO3Dev.SUMMON then
				Duel.Hint(HINT_SELECTMSG,p,DEV_CARD)
				local code=Duel.AnnounceCard(p)
				local side=number(p,1)==0 and p or 1-p
				local mode, pos=number(p,1), number(p,1)
				local tc=mode==YO3Dev.FLIP and find(side,code,{LOCATION_MZONE}) or find(side,code,FROM_HAND) or Duel.CreateToken(side,code)
				if tc then summon(tc,side,mode,pos) end
			elseif op==YO3Dev.MOVE then
				Duel.Hint(HINT_SELECTMSG,p,DEV_CARD)
				local code=Duel.AnnounceCard(p)
				local side=number(p,1)==0 and p or 1-p
				local place, pos, zone=number(p,1), number(p,1), number(p,1)
				local tc=find(side,code,FROM_FIELD)
				if tc then put(tc,side,place,pos,zone) end
			elseif op==YO3Dev.CLEAR then
				local side=number(p,1)==0 and p or 1-p
				local g=Duel.GetFieldGroup(side,LOCATION_ONFIELD,0)
				if #g>0 then Duel.SendtoGrave(g,REASON_RULE) end
			end
		end
	end)
	Duel.RegisterEffect(e,p)
end
