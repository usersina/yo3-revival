--パワー・ボンド (Anime)
--Power Bond (Anime)
--yo3-revival override: ProjectIgnis' script, with the damage taken once, in the End Phase of the turn Power Bond was
--activated, by the player who activated it: the later anime card's text (GX episodes 51 on: "During the End Phase of this
--turn, the player who activated this card takes damage equal to the original ATK of the Special Summoned monster"), as the
--game's own card. Upstream scripts the early anime text ("during the End Phase of their turn") and took the damage again in
--every one of that player's End Phases while the monster stayed on the field. The doubled ATK is upstream's.
local s,id=GetID()
function s.initial_effect(c)
	Fusion.RegisterSummonEff{handler=c,fusfilter=aux.FilterBoolFunction(Card.IsRace,RACE_MACHINE),stage2=s.stage2}
end
function s.stage2(e,tc,tp,sg,chk)
	if chk~=1 then return end
	local ogatk=tc:GetBaseAttack()
	local e1=Effect.CreateEffect(e:GetHandler())
	e1:SetType(EFFECT_TYPE_SINGLE)
	e1:SetCode(EFFECT_SET_ATTACK)
	e1:SetValue(tc:GetAttack()*2)
	e1:SetReset(RESET_EVENT+RESETS_STANDARD)
	tc:RegisterEffect(e1,true)
	local e2=Effect.CreateEffect(e:GetHandler())
	e2:SetType(EFFECT_TYPE_FIELD+EFFECT_TYPE_CONTINUOUS)
	e2:SetCode(EVENT_PHASE+PHASE_END)
	e2:SetCountLimit(1)
	e2:SetLabel(ogatk)
	e2:SetReset(RESET_PHASE+PHASE_END)
	e2:SetOperation(s.damop)
	Duel.RegisterEffect(e2,tp)
end
function s.damop(e,tp,eg,ep,ev,re,r,rp)
	Duel.Damage(tp,e:GetLabel(),REASON_EFFECT)
end
