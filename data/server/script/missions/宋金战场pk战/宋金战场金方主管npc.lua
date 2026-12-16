--接任务的Npc
--·参与的玩家等级必须大于40级；
--·宋方的玩家必须要到衡山独孤剑处报名；
--·金方的玩家必须要到汴京衙门口金国武将处报名；
--·报名时需要交纳一定的金钱；
-- Update by Dan_Deng(2003-10-23) 通过对话切换到战场外的，需要更改战斗状态为1

Include("宋金战场头文件.lua");


function main()


local State = GetMissionV(1) 

--未开始
if (State == 0 ) then 
	Say("Đại quân của ta vẫn chưa xuất phát! Hãy tạm thời nghỉ ngơi đợi tin nhé!",0);
--	NewWorld(44, 1585,3215)
	NewWorld(100,1406,3486)
	SetFightState(1)
	return
end;

--异常情况直接退出
if (State > 2) then
--	NewWorld(44, 1585,3215)
	NewWorld(100,1406,3486)
	SetFightState(1)
	return
end;

local GroupV = GetTask(SJTASKVLAUE);
result = 0;
--如果该玩家是已经报名过的，断线重连进来的，则扔进去
result = CheckLastBattle(2, State)
if (result == 1) then
	return
end

if (result == 2) then
	--此句话是敌方玩家与对方的报名Npc的对话
	--比如 你们这些宋国的草民!我们大金国将士们各各善战智勇,铁骑纵横......等，有得是眼色看
	Say("Kim quốc chúng ta, ai cũng là dũng sĩ thiện chiến, triều đình thối nát Tống quốc các ngươi sao xứng là đối thủ!",0)
end

--报名时期
if (State == 1 or State == 2) then 
	MSDIdx = PIdx2MSDIdx(1, PlayerIndex);
	if (MSDIdx > 0) then 
		nGroup = GetMSIdxGroup(1, MSDIdx);
 		
 		if ( nGroup == 2 ) then 
 		--此句话是本方已报名的玩家与报名Npc的对话
    		Say("Thề chết cũng trung thành với Đại Kim! Đi nào! Hỡi các dũng sĩ Kim quốc!",0)
  		else
    		Say("Kim quốc chúng ta, ai cũng là dũng sĩ thiện chiến, triều đình thối nát Tống quốc các ngươi sao xứng là đối thủ!",0);
  		end
	
		return
	end;
end;

if (State == 1) then
	if (GetMSPlayerCount(1,2) >= MAX_J_COUNT) then
		Say("Quân lực của ta hiện giờ đã dư sức tiêu diệt Tống quân. Tráng sĩ xin đợi trận sau nhé!", 0)
	return
	end;
	
	--比如,目前宋国国力不振，宋国百姓生灵涂炭，我们大金国。。。。
	Say("Tống triều đã đến lúc bại vong! Các ngươi có muốn cùng chúng ta hưởng vinh hoa phú quý không? Chỉ cần đẳng cấp trên 40, ủng hộ 3000 lượng là có thể xông pha giết địch!",2, "Ta tham gia. /Yes", "Để ta suy nghĩ lại!/No");
end;

--交战时期
if (State == 2) then 
	--此为在战斗正式打响之后，其它未报名玩家与报名Npc的对话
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
  Msg2Player("Hoan nghênh bạn gia nhập! Các dũng sĩ Kim quốc! Hãy tiến vào chiến trường! ");
  V = GetMissionV(6);
  SetMissionV(6, V + 1);
  SJ_JoinJ();
  SetTask(SJKILLNPC,0);
  SetTask(SJKILLPK,0);
  --CheckGoFight()
  return 
  end;
end;

Say("Bạn chưa đủ 40 cấp hoặc không mang đủ tiền",0);
end;

function No()
Say("Mau về suy nghĩ đi! Thời gian còn lại không nhiều đâu!",0);
end;

