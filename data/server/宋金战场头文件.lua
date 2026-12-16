FRAME2TIME = 18;	--18帧游戏时间相当于1秒钟
MAX_S_COUNT = 100;
MAX_J_COUNT = 100;
TIMER_1 = 20 * FRAME2TIME; --20秒公布一下战况
TIMER_2 = 60 * 60  * FRAME2TIME; -- 交战时间为1小时

MS_STATE = 1; --任务中记录任务状态的变量ID
--该变量指向的状态值0表示战役为打开，1表示战役报名中，2表示战役战斗进行中，3表示战役刚刚结束了

MS_SJTASKID = 20;
MS_J_DEATHCOUNT = 3; --任务中记录金玩家伤亡数量的变量ID
MS_S_DEATHCOUNT = 4; --任务中记录宋玩家伤亡数量的变量ID

MS_S_SIGHCOUNT  = 5;--任务中宋方共报名的人数
MS_J_SIGHCOUNT  = 6;--任务中金方共报名的人数
MS_KEY = 7;		--记录当前地图下任务的一个key，即一个随机生成的数定

MS_S_NPCDEATH = 8; -- 任务中记录宋战斗Npc死亡的数量的任务变量ID
MS_J_NPCDEATH = 9; -- 任务中记录金战斗Npc死亡的数量的任务变量ID

MS_NEWSVALUE = 10; --任务中存放新闻变量的地方

MS_S_SHOWKING = 11; --0 means uncondition, 1 means condition but time no come ,2 mean all condition is ok ,and have showed.
MS_J_SHOWKING = 12;
MS_FIRSTSHOW = 13; --1 means Song , 2 means Jing


SJTASKID = 230; 	--记录玩家当前任务ID
SJTASKVLAUE = 231; 	--记录玩家当前任务的值,记录所属方,宋为1，金为2
SJTASKKEY = 232; 	--记录玩家当前任务的key号
SJKILLNPC = 233; 	--记录玩家杀Npc数量
SJKILLPK = 234; 	--记录玩家PK玩家数量

MS_TOTALPK = 250;	--记录玩家打死其它玩家的总次数
MS_TOTALKO = 251;	--记录玩家在PK战役中被打死的总次数

MS_SHOWKINGCOUNT = 100; --某方Npc伤亡数量，当伤亡数量超过该值时，则主将可能出现
MS_PKCOUNT	= 50;--某方玩家伤亡数量,当数量超过该值，则主将可能出现


GO_TIME =  1800 * FRAME2TIME  / TIMER_1; -- 报名时间为半小时
SHOWKINGTIME1 = 3600 * FRAME2TIME / TIMER_1 ;
SHOWKINGTIME2 = 4200 * FRAME2TIME / TIMER_1;

MS_SIGN_MONEY = 3000; --报名费


sj_aryItems = {
	{ "Tiên Thảo Lộ ", {6,1,71,1,0,0}, 20 },
	{ "Gia Bào hoàn", {6,0,2,1,0,0}, 5 },
	{ "Cao Trung hoàn", {6,0,5,1,0,0}, 5 },
	{ "Cao Thiểm hoàn", {6,0,4,1,0,0}, 5 },
	{ "Trường Mệnh hoàn", {6,0,1,1,0,0}, 5 },
	{ "Phi Tốc hoàn", {6,0,6,1,0,0}, 5 },
	{ "Độc Phòng hoàn", {6,0,10,1,0,0}, 5 },
	{ "Băng Phòng hoàn", {6,0,7,1,0,0}, 5 },
	{ "Hỏa Phòng hoàn", {6,0,9,1,0,0}, 5 },
	{ "Lôi Phòng hoàn", {6,0,8,1,0,0}, 5 },
	{ "Đại Lực hoàn", {6,0,3,1,0,0}, 30 },
	{ "Pháo Hoa", {6,0,11,1,0,0}, 1 },
	{ "Mai Khôi Hoa Vũ ", {6,0,20,1,0,0}, 2 },
	{ "Tâm Tâm Tương ánh phù ", {6,1,18,1,0,0}, 5 },
		}
-------------------------------------------------------------------------
function GameOver()
idx = 0;

for i = 1 , 500 do 
	idx, pidx = GetNextPlayer(1,idx, 0);
	if (idx == 0) then 
 		break
 	end;
	if ( GetMSIdxGroup(1, idx) == 2) then --jing
		PlayerIndex = pidx;
		camp = GetCamp();
		SetCurCamp(camp);
		SetTaskTemp(200,0);
		SetLogoutRV(0);
		SetDeathScript("");
		SetRevPos(100,45)
--		SetFightState(1)
		SetFightState(0)		-- 打完仗后改为非战斗状态（by Dan_Deng）
		NewWorld(44, 1585,3215);
	else				--song
		PlayerIndex = pidx;
		camp = GetCamp();
		SetCurCamp(camp);
		SetTaskTemp(200,0)
		SetLogoutRV(0);
		SetDeathScript("");
		SetRevPos(78,33)
--		SetFightState(1)
		SetFightState(0)		-- 打完仗后改为非战斗状态（by Dan_Deng）
		NewWorld(44, 886,4499);
	end;
end;


end;
-------------------------------------------------------------------------
function SJ_JoinJ()
AddMSPlayer(1,2);
SetCurCamp(2);
SetTaskTemp(200,1)
SetFightState(0);
SetLogoutRV(1);
SetPos(47584/32, 106880/32);
--SetRevPos(100,45)
SetRevPos(44,50)
SetTask(SJTASKID, MS_SJTASKID);
SetTask(SJTASKKEY, GetMissionV(MS_KEY));
SetTask(SJTASKVLAUE, 2);
str = GetName().."<#> Gia nhập phe Kim";
Msg2MSAll(1,str);
SetDeathScript("\\script\\missions\\宋金战场pk战\\主角死亡1.lua");

--此为玩家交了报名费，正式加入队伍是提示对话

Talk(2, "", "Địch quân vẫn chưa xuất hiện! Các chiến sĩ hãy tạm thời nghỉ ngơi đợi tin nhé!", "Sau khi phát hiện quân Tống mọi người phải nghe hiệu lệnh của thủ lĩnh! Ai lấy được thủ cấp của Tống quân Nguyên Soái trước sẽ có trọng thưởng");
end;
-------------------------------------------------------------------------

function SJ_JoinS()
AddMSPlayer(1,1);
SetCurCamp(1);
SetTaskTemp(200,1);
SetFightState(0);
str = GetName().."<#> Gia nhập phe Tống";
SetLogoutRV(1);
SetDeathScript("\\script\\missions\\宋金战场pk战\\主角死亡.lua");
--SetRevPos(78,33)
SetRevPos(44,49)
SetPos(31168/32, 133472/32);
Msg2MSAll(1,str);
SetTask(SJTASKID, MS_SJTASKID);
SetTask(SJTASKKEY, GetMissionV(MS_KEY));
SetTask(SJTASKVLAUE, 1);
Talk(2,"","Hoan nghênh tráng sĩ gia nhập Tống quân! Đại quân của ta vẫn chưa xuất phát! Hãy tạm thời nghỉ ngơi đợi tin nhé!","Sau khi có hiệu lệnh, chiến đấu lập tức bắt đầu!");
end;

-------------------------------------------------------------------------
--Group表示对话的主管是哪方的，1为宋，2为金方
--State表示当前战役的状态
function CheckLastBattle(Group, State)

if (Group == 1) then 
	JoinFun = SJ_JoinS;
else
	JoinFun = SJ_JoinJ;
end;

local MKey = GetMissionV(MS_KEY); --当前战役的唯一Key码
local Taskid = GetTask(SJTASKID); --该战役类型的ID
local TaskV = GetTask(SJTASKVLAUE);

if (Taskid == MS_SJTASKID) then 
	local TaskKey = GetTask(SJTASKKEY)
    if (TaskKey == MKey) then 
		if (TaskV == Group) then
			JoinFun();
			if (State == 2) then
				SetFightState(1);
			end;
			Msg2Player("Hoan nghênh bạn quay lại chiến trường!");
		elseif (State == 2) then
			return 2 --表示非当前阵营
		else 
			return 0
		end
		return 1;
	else
--		Say("你擅离职守来到了错误的战场！",0);
		return 0;
	end;
end;
return 0;
end;
--------------------------------------------------------------------------
-----将秒传换成分与秒，比如62s = 1m2s
function GetMinAndSec(nSec)
nRestMin = floor(nSec / 60);
nRestSec = mod(nSec,60)
return nRestMin, nRestSec;
end;
---------------------------------------------------------------------------
------------------------检查是否可以让主将出现了--------------------------
function CheckShowKing(Group)

if (Group == 1) then 
	groupvalue1 = MS_S_NPCDEATH; --记录S方Npc死亡数量的参数Id
	groupvalue2 = MS_S_DEATHCOUNT;--记录S方玩家死亡数量的参数Id
else
	groupvalue1 = MS_J_NPCDEATH;
	groupvalue2 = MS_J_DEATHCOUNT;
end;

NpcDCount = GetMissionV(groupvalue1);

if (NpcDCount < MS_SHOWKINGCOUNT) then
	return 0;
end;

PlayerDCount = GetMissionV(groupvalue2);

if (PlayerDCount < MS_PKCOUNT) then
	return 0;
end;

if (Group == 1) then 
	SetMissionV(MS_S_SHOWKING, 1)
else
	SetMissionV(MS_J_SHOWKING, 1)
end;

return 1;

end;
