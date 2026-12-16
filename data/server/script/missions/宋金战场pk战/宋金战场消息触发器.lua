Include("宋金战场头文件.lua");
function OnTimer()
	timestate = GetMissionV(MS_STATE);
	V = GetMissionV(MS_NEWSVALUE);
	SetMissionV(MS_NEWSVALUE,V + 1);

--报名阶段
if (timestate == 1) then 
	ReportMemberState(V);
elseif (timestate == 2) then 
	ReportBattle(V);

-- [M-songjin3 cut] Nhánh ShowTheKing/SHOWKINGTIME1/SHOWKINGTIME2 (triệu hồi đại tướng theo mốc giờ): header repo chưa có ShowTheKing/HideNpc; backlog.
elseif (timestate == 3) then 
	Msg2MSAll("Chiến dịch kết thúc ");
	StopMissionTimer(1,1);
end;

end;

function ReportMemberState(V)
--在报名期间，系统定期通知玩家当前的报名情况

if (V == GO_TIME) then
	if (GetMSPlayerCount(1,1) <= 10 or GetMSPlayerCount(1,2) <= 10) then
		AddGlobalCountNews("Thời gian báo danh chiến trường Tống Kim đã đến, nhưng hiện giờ số người của đôi bên chưa phù hợp yêu cầu, trận chiến lần này bị hủy bỏ! ");
		-- [M-songjin3 cut] GiveBackBonus: header repo chưa có hàm; hoàn phí đăng ký là backlog.
		CloseMission(1)
		return
	else
		AddGlobalCountNews("Thời gian báo danh chiến trường Tống Kim đã đến, trận chiến chính thức bắt đầu! ",3);
		logstr = "<#>Trận chiến Tống Kim chính thức bắt đầu!, số lượng người tham gia chiến đấu cho đôi bên Tống Kim là "..GetMSPlayerCount(1,1).."<#>:"..GetMSPlayerCount(1,2);
		-- [M-songjin3 cut] WriteLog: engine repo chưa đăng ký API; bỏ log (backlog).
		Msg2MSAll(1, logstr)
		RunMission(1);
		return
	end
end;

if (mod(V, 18) == 0) then 
	RestTime = (GO_TIME - V) * 1800 / GO_TIME;
	RestMin, RestSec = GetMinAndSec(RestTime);
	local str1 = "<#>Tống Kim đại chiến đang cho báo danh, những người muốn tham gia hãy nhanh chân đến hai cửa vào chiến trường Tống Kim, thời gian báo danh còn lại là: "..RestMin.."<#>Phút. Điều kiện tham chiến: Đẳng cấp ít nhất là 40, phí báo danh 3000 lượng. ";
	AddGlobalCountNews(str1, 2);
end;

--str = "<#>报名阶段:宋、金双方当前总人数为:"..GetMSPlayerCount(1,1).."<#>:"..GetMSPlayerCount(1,2);
--Msg2MSAll(1, str);

end;

function ReportBattle(V)
--战斗进行过程中，系统定期通知各方的阵亡情况
	s_death = GetMissionV(4) + GetMissionV(8);
	j_death = (GetMissionV(3) + GetMissionV(9));
	gametime = (floor(GetMSRestTime(1,5)/18));

	RestMin, RestSec = GetMinAndSec(gametime);

	s_dpk  = GetMissionV(MS_S_DEATHCOUNT);
	j_dpk  = GetMissionV(MS_J_DEATHCOUNT);
	s_dnpc = GetMissionV(MS_S_NPCDEATH);
	j_dnpc = GetMissionV(MS_J_NPCDEATH);

	s_result = floor(j_dpk * 1.5 + j_dnpc);
	j_result = floor(s_dpk * 1.5 + s_dnpc);
	
	str1 = "<#>giai đoạn chiến đấu: Tình hình thương vong hiện giờ: Quân Tống "..s_death.."<#>Người, tổng cộng "..s_result.."<#>; Quân Kim "..j_death.."<#>Người, tổng cộng "..j_result.."<#>. Thời gian còn lại: "..RestMin.."<#>phút"..RestSec.."<#> giây";

	Msg2MSAll(1, str1);

--全球公告战况功能关闭 2004.11.5
--	if (mod(V, 24) == 0) then
--		str2 = "宋金战场正在进行激烈的战斗!目前宋金伤亡为"..s_death..":"..j_death;
--		AddGlobalCountNews(str2 , 1);
--	end;

end;
 