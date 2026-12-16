--接任务的Npc
--·参与的玩家等级必须大于40级；
--·宋方的玩家必须要到衡山独孤剑处报名；
--·金方的玩家必须要到汴京衙门口金国武将处报名；
--·报名时需要交纳一定的金钱；

Include("宋金战场头文件.lua");

function main()

local State = GetMissionV(1) 

--未开始
if (State == 0 ) then 
	Say("Đại quân của ta vẫn chưa xuất phát! Hãy tạm thời nghỉ ngơi đợi tin nhé!",0);
	NewWorld(78,1768,3098)
	SetFightState(1)
	return
end;

--异常情况直接退出
if (State > 2) then
	NewWorld(78,1768,3098)
	SetFightState(1)
	return
end;


local GroupV = GetTask(SJTASKVLAUE);
--如果该玩家是已经报名过的，断线重连进来的，则扔进去
result = CheckLastBattle(1, State);
if (result == 1) then
	return
end

if (result == 2) then
	--此句话是敌方玩家与对方的报名Npc的对话
	Say("Người Kim bọn ngươi, xâm lược giang sơn, giết hại đồng bào ta! Ta thề quyết cùng bọn ngươi một mất một còn!",0)
end


--报名时期
if (State == 1 or State == 2) then 
	MSDIdx = PIdx2MSDIdx(1, PlayerIndex);
	if (MSDIdx > 0) then 
		nGroup = GetMSIdxGroup(1, MSDIdx);
 		
	if ( nGroup == 1) then 
    		Say("Quốc gia hưng vong, hất phu hữu trách! Bây giờ là lúc ta và các ngươi báo ơn đất nước!",0)
  		else
    		Say("Người Kim bọn ngươi, xâm lược giang sơn, giết hại đồng bào ta! Ta thề quyết cùng bọn ngươi một mất một còn!",0)
  		end
	
		return
	end;
end;

if (State == 1) then
	if (GetMSPlayerCount(1,1) >= MAX_S_COUNT) then
		Say("Quân lực của ta hiện giờ đã dư sức tiêu diệt Kim quân. Tráng sĩ xin đợi trận sau nhé!", 0)
	return
	end;
	
	Say("Quốc gia hưng vong, hất phu hữu trách! Bây giờ là lúc ta và các ngươi báo ơn đất nước! Chỉ cần đẳng cấp trên 40, ủng hộ 3000 lượng là có thể xông pha giết địch!",2,"Ta tham gia. /Yes", "Để ta suy nghĩ lại!/No");
end;

--交战时期
if (State == 2) then 
	Say("Tiền phương đang diễn ra chiến tranh, các vị hương thân xin tìm nơi khác lánh nạn ",0);
	return 
end;

end;

function Yes()
if (GetMissionV(1) ~= 1) then
	return
end
if (GetLevel() >= 40) then 
  if (Pay(MS_SIGN_MONEY) == 1) then
  Msg2Player("Hoan nghênh ngươi gia nhập. các Anh hùng Đại Tống, hãy nhanh chóng tiến ra chiến trường. ");
  V = GetMissionV(5);
  SetMissionV(5, V + 1);
  AddMSPlayer(1,1);
  SJ_JoinS();
  SetTask(SJKILLNPC,0);
  SetTask(SJKILLPK,0);
  --CheckGoFight()
  return 
  end;
end;

Say("Bạn chưa đủ 40 cấp hoặc không mang đủ tiền! ",0);

end;

function No()
Say("Mau về suy nghĩ đi! Thời gian còn lại không nhiều đâu!",0);
end;
